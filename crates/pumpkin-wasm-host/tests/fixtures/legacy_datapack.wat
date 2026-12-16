(component
  (import "pumpkin:plugin/datapack@0.2.0" (instance $packs
    (export "datapack-manager" (type $manager (sub resource)))
    (export "[method]datapack-manager.is-enabled"
      (func (param "self" (borrow $manager)) (param "name" string) (result bool)))))
  (alias export $packs "datapack-manager" (type $manager))
  (import "pumpkin:plugin/server@0.2.0" (instance $server
    (export "server" (type $s (sub resource)))
    (export "[method]server.get-player-count" (func (param "self" (borrow $s)) (result u32)))
    (export "[method]server.get-datapack-manager"
      (func (param "self" (borrow $s)) (result (own $manager))))))
  (alias export $server "server" (type $s))
  (core module $data (memory (export "memory") 1) (data (i32.const 0) "vanilla"))
  (core instance $data (instantiate $data))
  (core func $get (canon lower (func $server "[method]server.get-datapack-manager")))
  (core func $enabled (canon lower (func $packs "[method]datapack-manager.is-enabled")
    (memory (core memory $data "memory"))))
  (core func $drop (canon resource.drop $manager))
  (core func $release (canon resource.drop $s))
  (core module $probe
    (import "" "get" (func $get (param i32) (result i32)))
    (import "" "enabled" (func $enabled (param i32 i32 i32) (result i32)))
    (import "" "drop" (func $drop (param i32)))
    (import "" "release" (func $release (param i32)))
    (func (export "probe") (param i32) (result i32) (local $manager i32)
      local.get 0 call $get local.tee $manager
      i32.const 0 i32.const 7 call $enabled
      local.get $manager call $drop
      local.get 0 call $release))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "get" (func $get)) (export "enabled" (func $enabled))
    (export "drop" (func $drop)) (export "release" (func $release))))))
  (func (export "probe") (param "server" (borrow $s)) (result bool)
    (canon lift (core func $probe "probe"))))
