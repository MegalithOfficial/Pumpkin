(component
  (import "pumpkin:plugin/world@0.2.0" (instance $worlds
    (export "world" (type (sub resource)))))
  (alias export $worlds "world" (type $world))
  (import "pumpkin:plugin/gametest@0.2.0" (instance $tests
    (export "simulated-player" (type $player (sub resource)))
    (export "dimension" (type $dimension (eq $world)))
    (type $pos (record (field "dimension" (own $dimension))
      (field "x" f64) (field "y" f64) (field "z" f64)))
    (export "dimension-location" (type $location (eq $pos)))
    (type $mode (enum "survival" "creative" "adventure" "spectator"))
    (export "game-mode" (type $game-mode (eq $mode)))
    (export "spawn-simulated-player" (func
      (param "location" $location) (param "name" string) (param "game-mode" $game-mode)
      (result (result (own $player) (error string)))))))
  (core module $data
    (memory (export "memory") 1)
    (func (export "realloc") (param i32 i32 i32 i32) (result i32) i32.const 128))
  (core instance $data (instantiate $data))
  (core func $spawn (canon lower (func $tests "spawn-simulated-player")
    (memory (core memory $data "memory")) (realloc (core func $data "realloc"))))
  (core module $probe
    (import "" "memory" (memory 1))
    (import "" "spawn" (func $spawn (param i32 f64 f64 f64 i32 i32 i32 i32)))
    (func (export "run") (param i32) (result i32)
      local.get 0 f64.const 0 f64.const 64 f64.const 0
      i32.const 0 i32.const 0 i32.const 0 i32.const 16 call $spawn
      i32.const 16 i32.load8_u))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "memory" (memory $data "memory")) (export "spawn" (func $spawn))))))
  (func (export "run") (param "world" (own $world)) (result bool)
    (canon lift (core func $probe "run"))))
