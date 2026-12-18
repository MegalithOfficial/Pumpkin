(component
  (import "pumpkin:plugin/player@0.2.0" (instance $players
    (export "player" (type (sub resource)))))
  (alias export $players "player" (type $player))
  (import "pumpkin:plugin/server@0.2.0" (instance $server
    (export "server" (type $s (sub resource)))
    (type $sender (variant (case "console") (case "player" (own $player))))
    (export "command-sender" (type $command-sender (eq $sender)))
    (export "[method]server.execute-command" (func async
      (param "self" (borrow $s)) (param "command" string) (param "sender" $command-sender)))))
  (alias export $server "server" (type $s))
  (core module $data (memory (export "memory") 1) (data (i32.const 0) "list"))
  (core instance $data (instantiate $data))
  (core func $execute (canon lower (func $server "[method]server.execute-command")
    (memory (core memory $data "memory"))))
  (core module $probe
    (import "" "execute" (func $execute (param i32 i32 i32 i32 i32)))
    (func (export "run") (param i32 i32)
      local.get 0 i32.const 0 i32.const 4 i32.const 1 local.get 1 call $execute))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "execute" (func $execute))))))
  (func (export "run") (param "server" (borrow $s)) (param "player" (own $player))
    (canon lift (core func $probe "run"))))
