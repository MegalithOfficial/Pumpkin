(component
  (import "pumpkin:plugin/world@0.2.0" (instance $old
    (export "world" (type $world (sub resource)))
    (export "world-border" (type $border (sub resource)))
    (export "[method]world.get-border" (func (param "self" (borrow $world)) (result (own $border))))
    (export "[method]world.get-world-border" (func (param "self" (borrow $world)) (result (own $border))))
    (export "[method]world-border.set-size" (func (param "self" (borrow $border)) (param "size" f64)))
    (export "[method]world-border.get-target-diameter" (func (param "self" (borrow $border)) (result f64)))))
  (alias export $old "world" (type $world))
  (alias export $old "world-border" (type $border))
  (import "pumpkin:plugin/world@0.2.1" (instance $current
    (export "world" (type (eq $world)))
    (export "world-border" (type (eq $border)))
    (export "[static]world-border.of" (func (param "world" (borrow $world)) (result (own $border))))))
  (core func $a (canon lower (func $old "[method]world.get-border")))
  (core func $b (canon lower (func $old "[method]world.get-world-border")))
  (core func $of (canon lower (func $current "[static]world-border.of")))
  (core func $set (canon lower (func $old "[method]world-border.set-size")))
  (core func $get (canon lower (func $old "[method]world-border.get-target-diameter")))
  (core func $drop-world (canon resource.drop $world))
  (core func $drop (canon resource.drop $border))
  (core module $probe
    (import "" "a" (func $a (param i32) (result i32)))
    (import "" "b" (func $b (param i32) (result i32)))
    (import "" "of" (func $of (param i32) (result i32)))
    (import "" "set" (func $set (param i32 f64)))
    (import "" "get" (func $get (param i32) (result f64)))
    (import "" "drop-world" (func $drop-world (param i32)))
    (import "" "drop" (func $drop (param i32)))
    (func (export "run") (param i32) (result i32) (local $first i32) (local $second i32) (local $third i32)
      local.get 0 call $a local.set $first
      local.get 0 call $b local.set $second
      local.get 0 call $of local.set $third
      local.get 0 call $drop-world
      local.get $first f64.const 42 call $set
      local.get $first call $drop
      local.get $second call $get f64.const 42 f64.ne if unreachable end
      local.get $second call $drop
      local.get $third))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "a" (func $a)) (export "b" (func $b)) (export "of" (func $of))
    (export "set" (func $set)) (export "get" (func $get))
    (export "drop-world" (func $drop-world)) (export "drop" (func $drop))))))
  (func (export "run") (param "world" (own $world)) (result (own $border))
    (canon lift (core func $probe "run"))))
