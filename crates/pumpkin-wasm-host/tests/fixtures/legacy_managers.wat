(component
  (import "pumpkin:plugin/scheduler@0.2.0" (instance
    (export "schedule-delayed-task"
      (func (param "handler-id" u32) (param "delay-ticks" u64) (result u32)))
    (export "schedule-repeating-task"
      (func (param "handler-id" u32) (param "delay-ticks" u64) (param "period-ticks" u64) (result u32)))
    (export "cancel-task" (func (param "task-id" u32)))))
  (import "pumpkin:plugin/ipc@0.2.0" (instance
    (export "send-ipc-message"
      (func async (param "recipient" string) (param "message" (list u8))
        (result (result (result (list u8) (error string))))))))
  (import "pumpkin:plugin/uuid@0.2.0" (instance $ids
    (type $record (record (field "high" u64) (field "low" u64)))
    (export "uuid" (type (eq $record)))))
  (alias export $ids "uuid" (type $uuid))
  (import "pumpkin:plugin/datapack@0.2.0" (instance $packs
    (export "datapack-manager" (type $manager (sub resource)))
    (export "[method]datapack-manager.is-enabled"
      (func (param "self" (borrow $manager)) (param "name" string) (result bool)))))
  (alias export $packs "datapack-manager" (type $manager))
  (import "pumpkin:plugin/recipe@0.2.0" (instance $recipe
    (export "recipe-manager" (type (sub resource)))))
  (alias export $recipe "recipe-manager" (type $recipe))
  (import "pumpkin:plugin/enchantments@0.2.0" (instance $enchantment
    (export "enchantment-manager" (type $ench (sub resource)))
    (export "[method]enchantment-manager.has-enchantment"
      (func async (param "self" (borrow $ench)) (param "id" string) (result bool)))))
  (alias export $enchantment "enchantment-manager" (type $enchantment))
  (import "pumpkin:plugin/world@0.2.0" (instance $worlds
    (export "world" (type (sub resource)))
    (export "resolve-block-state" (func (param "name" string)
      (param "properties" (list (tuple string string))) (result (option u16))))
    (export "is-block-in-tag" (func (param "block-name" string) (param "tag" string) (result bool)))))
  (alias export $worlds "world" (type $world))
  (import "pumpkin:plugin/blocks@0.2.1" (instance $blocks
    (export "resolve-state" (func (param "name" string)
      (param "properties" (list (tuple string string))) (result (option u16))))))
  (import "pumpkin:plugin/player@0.2.0" (instance $players
    (export "player" (type $p (sub resource)))
    (export "get-world-players" (func (param "world-ref" (own $world)) (result (list (own $p)))))))
  (alias export $players "player" (type $player))
  (import "pumpkin:plugin/server@0.2.0" (instance $server
    (export "server" (type $s (sub resource)))
    (export "[method]server.get-recipe-manager"
      (func (param "self" (borrow $s)) (result (own $recipe))))
    (export "[method]server.get-enchantment-manager"
      (func (param "self" (borrow $s)) (result (own $enchantment))))
    (export "op-manager" (type $ops (sub resource)))
    (export "[method]server.get-op-manager"
      (func (param "self" (borrow $s)) (result (own $ops))))
    (export "[method]op-manager.is-op"
      (func (param "self" (borrow $ops)) (param "id" $uuid) (result bool)))
    (export "ban-manager" (type $bans (sub resource)))
    (export "[method]server.get-ban-manager"
      (func (param "self" (borrow $s)) (result (own $bans))))
    (export "[method]ban-manager.is-player-banned"
      (func (param "self" (borrow $bans)) (param "id" $uuid) (result bool)))
    (export "whitelist-manager" (type $whitelist (sub resource)))
    (export "[method]server.get-whitelist-manager"
      (func (param "self" (borrow $s)) (result (own $whitelist))))
    (export "[method]whitelist-manager.is-enabled"
      (func (param "self" (borrow $whitelist)) (result bool)))
    (export "[method]whitelist-manager.remove-player"
      (func (param "self" (borrow $whitelist)) (param "id" $uuid) (result bool)))
    (export "[method]whitelist-manager.add-player"
      (func (param "self" (borrow $whitelist)) (param "name" string)
       (param "id" $uuid) (result bool)))
    (export "[method]server.has-whitelist" (func (param "self" (borrow $s)) (result bool)))
    (export "[method]server.get-player-by-uuid"
      (func (param "self" (borrow $s)) (param "id" $uuid) (result (option (own $player)))))
    (export "[method]server.get-player-count-in-world"
      (func (param "self" (borrow $s)) (param "world-ref" (own $world)) (result u32)))
    (export "[method]server.get-player-count" (func (param "self" (borrow $s)) (result u32)))
    (export "[method]server.get-datapack-manager"
      (func (param "self" (borrow $s)) (result (own $manager))))))
  (alias export $server "server" (type $s))
  (core module $data (memory (export "memory") 1) (data (i32.const 0) "vanilla")
    (data (i32.const 128) "oak_log#logs")
    (data (i32.const 144) "bogusx")
    ;; One property pair, bogus=x.
    (data (i32.const 160) "\90\00\00\00\05\00\00\00\95\00\00\00\01\00\00\00")
    ;; The test world has no players, so the returned list needs no storage.
    (func (export "realloc") (param i32 i32 i32 i32) (result i32)
      local.get 3 if unreachable end i32.const 0))
  (core instance $data (instantiate $data))
  (core func $lookup (canon lower (func $server "[method]server.get-player-by-uuid")
    (memory (core memory $data "memory"))))
  (core func $old-state (canon lower (func $worlds "resolve-block-state")
    (memory (core memory $data "memory"))))
  (core func $state (canon lower (func $blocks "resolve-state")
    (memory (core memory $data "memory"))))
  (core func $tag (canon lower (func $worlds "is-block-in-tag")
    (memory (core memory $data "memory"))))
  (core func $players (canon lower (func $players "get-world-players")
    (memory (core memory $data "memory")) (realloc (core func $data "realloc"))))
  (core func $count-world (canon lower (func $server "[method]server.get-player-count-in-world")))
  (core func $count (canon lower (func $server "[method]server.get-player-count")))
  (core func $whitelisted (canon lower (func $server "[method]server.has-whitelist")))
  (core func $recipe (canon lower (func $server "[method]server.get-recipe-manager")))
  (core func $drop-recipe (canon resource.drop $recipe))
  (core func $enchantment (canon lower (func $server "[method]server.get-enchantment-manager")))
  (core func $drop-enchantment (canon resource.drop $enchantment))
  (core func $get (canon lower (func $server "[method]server.get-datapack-manager")))
  (core func $enabled (canon lower (func $packs "[method]datapack-manager.is-enabled")
    (memory (core memory $data "memory"))))
  (alias export $server "op-manager" (type $ops))
  (core func $ops (canon lower (func $server "[method]server.get-op-manager")))
  (core func $is-op (canon lower (func $server "[method]op-manager.is-op")))
  (core func $drop-ops (canon resource.drop $ops))
  (alias export $server "ban-manager" (type $bans))
  (core func $bans (canon lower (func $server "[method]server.get-ban-manager")))
  (core func $is-player-banned (canon lower (func $server "[method]ban-manager.is-player-banned")))
  (core func $drop-bans (canon resource.drop $bans))
  (alias export $server "whitelist-manager" (type $whitelist))
  (core func $list (canon lower (func $server "[method]server.get-whitelist-manager")))
  (core func $active (canon lower (func $server "[method]whitelist-manager.is-enabled")))
  (core func $remove (canon lower (func $server "[method]whitelist-manager.remove-player")))
  (core func $drop-list (canon resource.drop $whitelist))
  (core func $drop (canon resource.drop $manager))
  (core func $release (canon resource.drop $s))
  (core module $probe
    (import "" "memory" (memory 1))
    (import "" "lookup" (func $lookup (param i32 i64 i64 i32)))
    (import "" "old-state" (func $old-state (param i32 i32 i32 i32 i32)))
    (import "" "state" (func $state (param i32 i32 i32 i32 i32)))
    (import "" "tag" (func $tag (param i32 i32 i32 i32) (result i32)))
    (import "" "players" (func $players (param i32 i32)))
    (import "" "count-world" (func $count-world (param i32 i32) (result i32)))
    (import "" "count" (func $count (param i32) (result i32)))
    (import "" "whitelisted" (func $whitelisted (param i32) (result i32)))
    (import "" "recipe" (func $recipe (param i32) (result i32)))
    (import "" "drop-recipe" (func $drop-recipe (param i32)))
    (import "" "enchantment" (func $enchantment (param i32) (result i32)))
    (import "" "drop-enchantment" (func $drop-enchantment (param i32)))
    (import "" "ops" (func $ops (param i32) (result i32)))
    (import "" "is-op" (func $is-op (param i32 i64 i64) (result i32)))
    (import "" "drop-ops" (func $drop-ops (param i32)))
    (import "" "bans" (func $bans (param i32) (result i32)))
    (import "" "is-player-banned" (func $is-player-banned (param i32 i64 i64) (result i32)))
    (import "" "drop-bans" (func $drop-bans (param i32)))
    (import "" "list" (func $list (param i32) (result i32)))
    (import "" "active" (func $active (param i32) (result i32)))
    (import "" "remove" (func $remove (param i32 i64 i64) (result i32)))
    (import "" "drop-list" (func $drop-list (param i32)))
    (import "" "get" (func $get (param i32) (result i32)))
    (import "" "enabled" (func $enabled (param i32 i32 i32) (result i32)))
    (import "" "drop" (func $drop (param i32)))
    (import "" "release" (func $release (param i32)))
    (func (export "probe") (param i32 i32 i32) (result i32) (local $manager i32)
      local.get 0 call $get local.tee $manager
      i32.const 0 i32.const 7 call $enabled
      local.get $manager call $drop
      ;; The operator is offline. The call must write none over the sentinel.
      i32.const 8 i32.const 1 i32.store8
      local.get 0 i64.const 17 i64.const 31 i32.const 8 call $lookup
      i32.const 8 i32.load8_u i32.eqz i32.and
      i32.const 128 i32.const 7 i32.const 135 i32.const 5 call $tag i32.and
      ;; Legacy oak_log lookup ignored unknown properties. Current lookup rejects them.
      i32.const 128 i32.const 7 i32.const 160 i32.const 1 i32.const 176 call $old-state
      i32.const 176 i32.load8_u i32.and
      i32.const 128 i32.const 7 i32.const 160 i32.const 1 i32.const 176 call $state
      i32.const 176 i32.load8_u i32.eqz i32.and
      i32.const 68 i32.const -1 i32.store
      local.get 2 i32.const 64 call $players
      i32.const 68 i32.load i32.eqz i32.and
      local.get 0 call $count i32.eqz i32.and
      local.get 0 local.get 1 call $count-world i32.eqz i32.and
      local.get 0 call $whitelisted i32.and
      local.get 0 call $list local.tee $manager call $active i32.and
      local.get $manager i64.const 17 i64.const 31 call $remove i32.eqz i32.and
      local.get $manager call $drop-list
      local.get 0 call $ops local.tee $manager
      i64.const 17 i64.const 31 call $is-op i32.and
      local.get $manager call $drop-ops
      local.get 0 call $bans local.tee $manager
      i64.const 17 i64.const 31 call $is-player-banned i32.eqz i32.and
      local.get $manager call $drop-bans
      local.get 0 call $recipe call $drop-recipe
      local.get 0 call $enchantment call $drop-enchantment
      local.get 0 call $release))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "memory" (memory $data "memory")) (export "lookup" (func $lookup))
    (export "old-state" (func $old-state)) (export "state" (func $state))
    (export "tag" (func $tag)) (export "players" (func $players))
    (export "count-world" (func $count-world))
    (export "count" (func $count)) (export "whitelisted" (func $whitelisted))
    (export "recipe" (func $recipe)) (export "drop-recipe" (func $drop-recipe))
    (export "enchantment" (func $enchantment)) (export "drop-enchantment" (func $drop-enchantment))
    (export "ops" (func $ops)) (export "is-op" (func $is-op)) (export "drop-ops" (func $drop-ops))
    (export "bans" (func $bans)) (export "is-player-banned" (func $is-player-banned)) (export "drop-bans" (func $drop-bans))
    (export "list" (func $list)) (export "active" (func $active))
    (export "remove" (func $remove))
    (export "drop-list" (func $drop-list))
    (export "get" (func $get)) (export "enabled" (func $enabled))
    (export "drop" (func $drop)) (export "release" (func $release))))))
  (func (export "probe") (param "server" (borrow $s)) (param "world" (own $world))
    (param "players-world" (own $world)) (result bool)
    (canon lift (core func $probe "probe"))))
