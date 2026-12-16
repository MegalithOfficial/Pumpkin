"""Run with python3 and the wasm32-wasip3 target installed. Builds in a private workspace."""

import json
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TARGET = "wasm32-wasip3"


def replace(path, old, new):
    text = path.read_text()
    assert old in text, path
    path.write_text(text.replace(old, new))


def run(work):
    for name in ("tools", "crates", "assets"):
        shutil.copytree(ROOT / name, work / name)
    for name in ("Cargo.lock", "Cargo.toml", "rust-toolchain.toml"):
        shutil.copy(ROOT / name, work)

    def cargo(command, *args):
        subprocess.run(
            ["cargo", command, "--locked", "--target-dir", work / "target", *args],
            cwd=work, check=True,
        )

    def codegen(*args):
        cargo("run", "-p", "pumpkin-codegen", "--", *args)

    server = work / "run"
    plugins = server / "plugins"
    plugins.mkdir(parents=True)
    sdk = work / "crates/pumpkin-plugin-api"

    def guest(name, method):
        (sdk / "tests/fixture/component.rs").write_text("""
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin, host::logging};
struct Probe;
impl Plugin for Probe {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "NAME".into(), version: "1.0.0".into(), authors: vec![],
            description: "Cross minor probe".into(), dependencies: vec![], permissions: vec![],
        }
    }
    async fn on_load(&self, _context: Context) -> Result<()> {
        let limit = pumpkin_plugin_api::server_status::get_max_players();
        logging::METHOD(logging::Level::Info, &format!("NAME limit={limit}"));
        Ok(())
    }
}
register_plugin!(Probe);
""".replace("NAME", name).replace("METHOD", method))
        cargo("build", "-p", "pumpkin-plugin-api", "--target", TARGET, "--example", "component_fixture")
        shutil.copy(work / "target" / TARGET / "debug/examples/component_fixture.wasm",
                    plugins / (name + ".wasm"))

    guest("oldprobe", "log")
    codegen("api", "freeze", "0.2")
    codegen("api", "new", "0.3")
    compiler = work / "tools/pumpkin-api-compiler"
    for file in ("lib.rs", "output.rs"):
        replace(compiler / "src" / file, "v0_2", "v0_3")
    replace(compiler / "src/lib.rs", 'version: "0.2"', 'version: "0.3"')
    replace(sdk / "src/lib.rs", "@0.2.1", "@0.3.0")
    replace(sdk / "src/logging.rs", "LogLevel, log}", "LogLevel, write as log}")
    replace(work / "crates/pumpkin-plugin-host/src/logging.rs", "pub fn log(", "pub fn write(")
    path = compiler / "contracts/v0_3/migration.json"
    codegen("event-wit-sync")
    draft = subprocess.check_output(
        ["cargo", "run", "--locked", "--target-dir", work / "target", "-p",
         "pumpkin-codegen", "--", "api", "draft", "0.3"], cwd=work, text=True,
    )
    assert "pumpkin:plugin/logging/log" in draft, draft
    migration = json.loads(path.read_text())
    migration["rules"]["renames"]["pumpkin:plugin/logging/log"] = "pumpkin:plugin/logging/write"
    path.write_text(json.dumps(migration))
    codegen("api", "check")
    guest("newprobe", "write")
    cargo("build", "-p", "pumpkin")
    (server / "pumpkin.toml").write_text(
        '[networking.java]\naddress="127.0.0.1:0"\n[networking.bedrock]\nenabled=false\n'
        '[telemetry]\nenabled=false\n'
    )
    log = server / "run.log"
    with log.open("w") as output, subprocess.Popen(
        [work / "target/debug/pumpkin"], cwd=server, stdin=subprocess.PIPE,
        stdout=output, stderr=subprocess.STDOUT,
    ) as child:
        try:
            for _ in range(240):
                if child.poll() is not None or "Server is now running" in log.read_text():
                    break
                time.sleep(0.5)
            child.communicate(b"plugins\nstop\n", timeout=60)
        finally:
            if child.poll() is None:
                child.kill()
    text = log.read_text()
    assert child.returncode == 0 and "Plugins (2)" in text, text
    assert "oldprobe limit=" in text and "newprobe limit=" in text, text


if __name__ == "__main__":
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as directory:
        run(Path(directory))
