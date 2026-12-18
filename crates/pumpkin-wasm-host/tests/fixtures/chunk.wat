(component
  (import "pumpkin:plugin/world@0.2.0" (instance $old
    (export "chunk" (type $chunk (sub resource)))
    (export "[method]chunk.get-x" (func (param "self" (borrow $chunk)) (result s32)))
    (export "[method]chunk.set-inhabited-time" (func (param "self" (borrow $chunk)) (param "time" s64)))))
  (alias export $old "chunk" (type $chunk))
  (import "pumpkin:plugin/world@0.3.0" (instance $current
    (export "chunk" (type $current-chunk (eq $chunk)))
    (export "[method]chunk.inhabited-time" (func (param "self" (borrow $current-chunk)) (result s64)))))
  (core func $x (canon lower (func $old "[method]chunk.get-x")))
  (core func $write (canon lower (func $old "[method]chunk.set-inhabited-time")))
  (core func $read (canon lower (func $current "[method]chunk.inhabited-time")))
  (core func $drop (canon resource.drop $chunk))
  (core module $probe
    (import "" "x" (func $x (param i32) (result i32)))
    (import "" "write" (func $write (param i32 i64)))
    (import "" "read" (func $read (param i32) (result i64)))
    (import "" "drop" (func $drop (param i32)))
    (func (export "run") (param i32) (result i64)
      local.get 0 call $x i32.const -3 i32.ne if unreachable end
      local.get 0 i64.const 42 call $write
      local.get 0 call $read
      local.get 0 call $drop))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "x" (func $x)) (export "write" (func $write))
    (export "read" (func $read)) (export "drop" (func $drop))))))
  (func (export "run") (param "chunk" (own $chunk)) (result s64)
    (canon lift (core func $probe "run"))))
