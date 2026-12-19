(component
  (import "pumpkin:plugin/player@0.2.0" (instance $old
    (export "player" (type $player (sub resource)))
    (export "[method]player.set-health" (func (param "self" (borrow $player)) (param "health" f32)))
    (export "[method]player.get-health" (func (param "self" (borrow $player)) (result f32)))
    (export "[method]player.set-sneaking" (func (param "self" (borrow $player)) (param "sneaking" bool)))
    (export "[method]player.is-sneaking" (func (param "self" (borrow $player)) (result bool)))
    (export "[method]player.hide-player" (func (param "self" (borrow $player)) (param "other" (own $player))))))
  (alias export $old "player" (type $player))
  (core func $drop (canon resource.drop $player))
  (core func $set (canon lower (func $old "[method]player.set-health")))
  (core func $health (canon lower (func $old "[method]player.get-health")))
  (core func $sneak (canon lower (func $old "[method]player.set-sneaking")))
  (core func $sneaking (canon lower (func $old "[method]player.is-sneaking")))
  (core func $hide (canon lower (func $old "[method]player.hide-player")))
  (core module $probe
    (import "" "set" (func $set (param i32 f32)))
    (import "" "health" (func $health (param i32) (result f32)))
    (import "" "sneak" (func $sneak (param i32 i32)))
    (import "" "sneaking" (func $sneaking (param i32) (result i32)))
    (import "" "hide" (func $hide (param i32 i32)))
    (import "" "drop" (func $drop (param i32)))
    (func (export "run") (param i32 i32) (result f32)
      local.get 0 f32.const 7.5 call $set
      local.get 0 i32.const 1 call $sneak
      local.get 0 call $sneaking i32.eqz if unreachable end
      local.get 0 local.get 1 call $hide
      local.get 0 call $health
      local.get 0 call $drop))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "set" (func $set)) (export "health" (func $health))
    (export "sneak" (func $sneak)) (export "sneaking" (func $sneaking))
    (export "drop" (func $drop)) (export "hide" (func $hide))))))
  (func (export "run") (param "viewer" (borrow $player)) (param "target" (own $player)) (result f32)
    (canon lift (core func $probe "run"))))
