(component
  (import "pumpkin:plugin/block-entity@0.2.0" (instance $blocks
    (export "barrel-block-entity" (type $barrel (sub resource)))
    (export "campfire-block-entity" (type $campfire (sub resource)))
    (export "container-block-entity" (type $container (sub resource)))
    (export "[method]barrel-block-entity.viewer-count"
      (func (param "self" (borrow $barrel)) (result u32)))
    (export "[method]campfire-block-entity.get-container"
      (func (param "self" (borrow $campfire)) (result (own $container))))))
  (alias export $blocks "barrel-block-entity" (type $barrel))
  (alias export $blocks "campfire-block-entity" (type $campfire))
  (alias export $blocks "container-block-entity" (type $container))
  (core func $viewers (canon lower (func $blocks "[method]barrel-block-entity.viewer-count")))
  (core func $container (canon lower (func $blocks "[method]campfire-block-entity.get-container")))
  (core func $drop (canon resource.drop $barrel))
  (core module $probe
    (import "" "viewers" (func $viewers (param i32) (result i32)))
    (import "" "drop" (func $drop (param i32)))
    (func (export "viewers") (param i32) (result i32)
      local.get 0 call $viewers
      local.get 0 call $drop))
  (core instance $probe (instantiate $probe (with "" (instance
    (export "viewers" (func $viewers))
    (export "drop" (func $drop))))))
  (func (export "viewers") (param "barrel" (borrow $barrel)) (result u32)
    (canon lift (core func $probe "viewers")))
  (func (export "container") (param "campfire" (borrow $campfire)) (result (own $container))
    (canon lift (core func $container))))
