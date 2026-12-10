# Human Written note
all the below is the plan the ai told me about how to get everything hooked up. I've got no idea how good or bad it is but wanted to write down what it audited and take appropriate action from there.

Nico 12/9/2026



# Player-Port Fighter Spawning Plan (all ai generated below, no human in loop)

## Goal

Make every spawned `Fighter` carry its controlling `PlayerControllerPort`, preserve that port from lobby registration through match spawning, and route each physical controller’s input only to the fighter tagged with the controller’s assigned port.

The minimum successful outcome is:

```text
ServerResource.port_player_map key
    -> FightResource.spawn_queue tuple
    -> spawned Fighter entity component
    -> per-port input dispatch
```

For every `(port, controller_id)` pairing, `controller_to_port_map[controller_id] == port` should mean that controller drives the spawned fighter tagged `port`. `port_player_map[port].is_some()` should mean that a fighter is spawned for `port`.

---

## Current State

Primary file: `gameSrc/src/systems/client/in_game.rs`

Relevant shared files:

- `gameSrc/src/systems/inputs/controller_port.rs`
- `gameSrc/src/systems/inputs/input.rs`
- `gameSrc/src/systems/inputs/mod.rs`
- `gameSrc/src/systems/server/server_resource.rs`
- `gameSrc/src/systems/server/server.rs`
- `gameSrc/src/systems/client/player.rs`
- `gameSrc/src/systems/client/lobby_client.rs`
- `gameSrc/src/systems/mod.rs`
- `gameSrc/src/game/fighter.rs`
- `gameSrc/src/game/fighter_data_loader.rs`
- `gameSrc/src/main.rs`

### Findings

1. `FightResource.spawn_queue` is already `VecDeque<(PlayerControllerPort, Fighter)>`.
2. `spawn_queue()` already pops `(port, fighter)` and passes `port` to `spawn_fighter()`.
3. `spawn_fighter()` accepts `player_controller_port`, but does not use it.
4. Spawned entities currently contain `Node`, `Sprite`, `Fighter`, and `Transform`; no controller-port component exists.
5. `PlayerControllerPort` is a `Clone`, `Eq`, `Hash`, `Debug`, `States`, `EnumIter`, `Default` enum with `One` through `Sixteen`. It is not currently a Bevy `Component`. It is not `Copy`.
6. `Fighter` is a `Copy` component containing only `fighter_stats`. No port field exists on `Fighter` or `FighterStats`.
7. `ServerResource.port_player_map` is `HashMap<PlayerControllerPort, Option<Player>>`. The port is the map key. `Player` contains `selected_fighter`, connection data, and player type; it does not contain a port.
8. `Player.selected_fighter` is `Option<Fighter>`.
9. `initialize_match()` iterates `port_player_map`, but discards the key.
10. `initialize_match()` `Some(fighter)` branch currently attempts `spawn_queue.push_back(fighter);`, which does not match `(PlayerControllerPort, Fighter)`.
11. `initialize_match()` `None` branch:
    - chooses `get_random_fighter_from_list()`;
    - calls `player.selected_fighter.insert(random_fighter)`;
    - mutates a local cloned `Player`, not `ServerResource`;
    - pushes nothing to `spawn_queue`.
12. `get_random_fighter_from_list()` currently picks `rngeesus::generate_rand_i16(1, 4)`, assumes fighter-list keys are `1..=4`, and panics if the key is absent. `get_fighter_list()` reads `character_id`s from `gameSrc/assets/data/fighter_list.toml`; that file currently contains IDs `1`, `2`, `3`, `4`.
13. Match flow:
    - `GameState::MatchStarting`
    - `initialize_match()`
    - `GameState::InMatch`
    - `MatchState::InProgress`
    - `spawn_queue()`
14. `MatchState` starts `Uninitialized`; `initialize_match()` only runs in `MatchState::Uninitialized`. `MatchState::Uninitialized`, `Initializing`, `InProgress`, and `Completed` are otherwise not reset around a rematch.
15. `spawn_queue()` currently spawns at most one fighter per `Update`, not one per frame requirement but slower match startup.
16. `LocalInputResource` has `controller_to_port_map: HashMap<String, PlayerControllerPort>` and `connected_player_ports: VecDeque<PlayerControllerPort>`.
17. `get_controller_id()` builds a controller key from gamepad vendor ID plus product ID. It does not guarantee uniqueness between two controllers with the same model.
18. `detect_connected_gamepads()` assigns controller IDs to ports using `get_available_local_port()`, which checks `connected_player_ports`, not `ServerResource.port_player_map`.
19. `detect_connected_gamepads()` automatically maps every detected controller; physical controllers can receive ports for which no lobby `Player` or spawned fighter exists.
20. `InGamePlugin::input_handler()` currently:
    - uses `par_iter()`;
    - retrieves controller ID;
    - reads `local_port` from `controller_to_port_map`;
    - does not use `local_port`;
    - has no fighter query;
    - contains `todo!("controlling players when not self hosting not currently supported")`.
21. `InGamePlugin::handle_local_input()` is unused `todo!()` scaffolding.
22. `InputPlugin::controller_handler()` is **already registered** during `GameState::InMatch` in `inputs/input.rs`, and `InGamePlugin::input_handler()` is also registered during `GameState::InMatch`. Both would process controller input unless consolidated.
23. `InputPlugin::controller_handler()` currently has an `Option<&PlayerControllerPort>` passed as `PlayerControllerPort`, an `Option` type mismatch.
24. `InputPlugin::local_controller_input()` currently logs buttons and sticks only. No actual per-port gamepad dispatch or fighter mutation exists.
25. Currently `InputPlugin::controller_handler()` has `todo!()` for `!local_lobby.hosted_locally`; a recognized controller would panic in remote mode. It is not currently protecting users from reaching that branch because the local type error prevents compilation.
26. Currently `inputs/input.rs` has additional in-progress compile blockers:
    - `gamepad_reader::InputReader` cannot be found;
    - `get_controller_id` is not in scope;
    - `local_controller_input` argument type mismatch.
27. Lobby creation sends one `PlayerConnectionMessage` with `Player::default()`, `ConnectionAction::Connect`, and `PlayerConnectionType::Local`.
28. `ServerResource::add_player_to_available_port()` uses `find_first_available_port()`, which returns the first empty `Port One` through `Port Sixteen`, then inserts `Some(player)` at that key.
29. `PlayerCharacterChangeMessage` has `player_port` and `Fighter`. `player_character_change_reader()` sets `player.selected_fighter = Some(message.fighter)` for the matching port.
30. Current lobby character-selection buttons all send `player_port: PlayerControllerPort::One`. Therefore multi-port per-player character selection is not implemented.
31. `Fighter::default()` has `character_id: 30`, which is not in the loaded `fighter_list`, but it is not automatically spawned; spawning uses `Fighter`s supplied by lobby or `get_fighter_list()`.
32. `spawn_fighter()` currently creates a world sprite but inserts Bevy UI `Node`. This may affect rendering; it is separate from controller-port tagging.
33. `spawn_fighter()` currently places generated pixel-scale coordinates into `Transform`. Whether sprite world coordinates or UI layout are intended is separate from controller-port tagging.
34. No current `Query<... Fighter ...>` was found consuming `Fighter` for per-port movement or attacks.

### Verified Baseline

A read-only `cargo check` was run against the current uncommitted working tree using an external `CARGO_TARGET_DIR`. No repository source files were changed.

Currently observed errors include:

```text
in_game.rs:
  push_back(fighter):
    expected `(PlayerControllerPort, Fighter)`, found `Fighter`

inputs/input.rs:
  unresolved import `crate::systems::inputs::gamepad_reader`
  cannot find function `get_controller_id`
  local_controller_input:
    expected `PlayerControllerPort`, found `Option<&PlayerControllerPort>`
```

There are also warnings for unused `name`, `local_port`, `player_controller_port`, `controller_id`, `player_port`, and unrelated in-progress lobby fields.

### Preserve Existing User Work

The repository already has uncommitted changes in:

- `DESIGN.md`
- `gameSrc/src/systems/client/in_game.rs`
- `gameSrc/src/systems/client/lobby_client.rs`
- `gameSrc/src/systems/inputs/input.rs`
- `gameSrc/src/systems/inputs/mod.rs`

Do not overwrite or discard user changes. Inspect `git diff` before editing. Revert only changes proven to be accidental in this task; do not reset the worktree.

---

## Recommended Design

### Component Type

Preferred minimal design:

```rust
#[derive(Component, Debug, Default, States, Eq, PartialEq, Hash, Clone, EnumIter)]
pub enum PlayerControllerPort {
    // existing variants...
}
```

Add `Component` to `PlayerControllerPort`, then insert that component on fighter entities. Reuse the existing shared port identifier instead of creating a duplicate number or separate port field.

Cleaner alternative if `Component` and `States` should remain separate concerns:

```rust
#[derive(Component, Clone, Debug, Eq, PartialEq)]
pub struct ControlledBy(pub PlayerControllerPort);
```

If `ControlledBy` is used, insert `ControlledBy(player_controller_port)`, query `&ControlledBy`, and compare `controlled_by.0`. The rest of the design is unchanged.

### Keep `Fighter` Unchanged

Do not add `PlayerControllerPort` to `Fighter`. Port ownership belongs to entity composition, not character data.

Do not change `FighterStats`, `Fighter::default()`, `fighter_data_loader`, or existing `Fighter { fighter_stats }` constructors for this task.

### Spawn Request Shape

Keep `(PlayerControllerPort, Fighter)` for minimum change.

Optional readability improvement:

```rust
pub struct FighterSpawnRequest {
    pub player_controller_port: PlayerControllerPort,
    pub fighter: Fighter,
}
```

Use `spawn_queue: VecDeque<FighterSpawnRequest>` only if tuple readability becomes a problem.

### Canonical Input System

Use **one** per-port input system.

Preferred: implement dispatch in `InputPlugin::controller_handler()` in `gameSrc/src/systems/inputs/input.rs`, because controller registration lives in `InputPlugin`.

Remove `InGamePlugin::input_handler()`, **or** implement it in `in_game.rs`, but do not leave both registered.

Remove `InGamePlugin::handle_local_input()` scaffolding once real dispatch exists.

---

## Step-By-Step Implementation Plan

### Phase 0 — Protect Existing Work and Establish Baseline

1. Confirm repository root: `/home/nico/solutions/gameDev/ActionBucket`.
2. Run `git status --short`.
3. Run `git diff`.
4. Identify which changes are user work versus changes created for this task.
5. Do not reset, checkout, overwrite, or revert unrelated uncommitted work.
6. Run baseline checks and record currently failing errors:
   ```bash
   cd gameSrc
   cargo check
   cargo test
   ```
7. Because current `inputs/input.rs` does not compile, either:
   - repair currently broken in-progress `InputPlugin` code first, or
   - verify `in_game.rs` separately in a scratch copy, without modifying repository scratch files in Plan mode; in implementation mode, apply the `in_game.rs` patch after the baseline is restored.
8. Format changed Rust files with `cargo fmt`, reviewing that `cargo fmt` does not reformat unrelated user work unintentionally. Prefer `rustfmt` on only changed files if repository-wide formatting would create noise.

### Phase 1 — Add `Component` to `PlayerControllerPort`

File: `gameSrc/src/systems/inputs/controller_port.rs`

1. Add `Component` to the derive list on `PlayerControllerPort`.
2. Preserve all existing variants, `repr(i8)`, `Default`, `States`, `EnumIter`, `Clone`, `Eq`, `PartialEq`, `Hash`, and `Debug`.
3. Do not derive `Copy`; call sites can clone.
4. If `Component` + `States` cannot coexist in this Bevy version, use `ControlledBy(PlayerControllerPort)` instead. Verify immediately with `cargo check`.
5. Add a compile/ECS test proving an entity can contain both `Fighter` and `PlayerControllerPort` (or `ControlledBy`).

### Phase 2 — Fix `initialize_match()` Port/Fighter Pairing

File: `gameSrc/src/systems/client/in_game.rs`

1. Change iteration to retain keys:
   ```rust
   for (port, player_option) in lobby.port_player_map.iter_mut() {
       // ...
   }
   ```
   Use `.iter()` plus cloned `Player` instead if write-back to lobby is not wanted.

2. Skip empty ports:
   ```rust
   let Some(player) = player_option else { continue; };
   ```
   With `.iter()`, use `if let Some(player) = player_option`, cloning `Player` only if necessary.

3. Build one `Fighter` for each occupied port.

#### `Some(fighter)` branch

If `Player.selected_fighter` is `Some(fighter)`, preserve that `Fighter`. Since `Fighter` is `Copy`, no clone is required.

Push:

```rust
fight_resource
    .spawn_queue
    .push_back((port.clone(), fighter));
```

#### `None` branch

1. Select a random valid fighter:
   ```rust
   let random_fighter = fight_resource.get_random_fighter_from_list();
   ```
2. Ensure `fight_resource.fighter_list` has been initialized before calling it.
3. Push:
   ```rust
   fight_resource
       .spawn_queue
       .push_back((port.clone(), random_fighter));
   ```
4. Optionally write back:
   ```rust
   player.selected_fighter = Some(random_fighter);
   ```
   This requires `.iter_mut()` and affects lobby consistency; it is not strictly required for spawning.
5. Do **not** rely on `player.selected_fighter.insert(...)` alone on a cloned `Player`.
6. Log the player/port/fighter as appropriate; retain existing `info!` and `warn!` context.
7. Keep `None` players from spawning only when deliberately choosing that policy. Currently the comment says `None` players receive random fighter selection, so prefer spawning them.

#### Recommended shape

```rust
for (port, player_option) in lobby.port_player_map.iter_mut() {
    let Some(player) = player_option else { continue; };

    let fighter = match player.selected_fighter {
        Some(fighter) => fighter,
        None => {
            let random_fighter = fight_resource.get_random_fighter_from_list();
            player.selected_fighter = Some(random_fighter); // optional
            random_fighter
        }
    };

    fight_resource
        .spawn_queue
        .push_back((port.clone(), fighter));
}
```

Check borrow checker details during implementation. `fight_resource` and `lobby` are separate `ResMut`s; calls must not hold conflicting borrows.

### Phase 3 — Improve Random Fighter Fallback

File: `gameSrc/src/systems/client/in_game.rs`

1. Replace hardcoded `1..=4` random IDs with selection from actual `fighter_list` contents.
2. Options:
   - collect keys into `Vec`, choose random index;
   - clone/copy random `Fighter` from `fighter_list.values()`;
   - verify `1`, `2`, `3`, `4` before using `1..=4`, but actual-key selection is preferable.
3. Preserve current panic only if no fallback policy is chosen. Better match-startup policy:
   - log `error!`/`warn!`;
   - skip only the affected player; or
   - use `Fighter::default()` only if it is known to be renderable.
4. Do not invent a `FighterStats` layout. Copy an existing valid `Fighter` from `fighter_list`.
5. Keep fighter-list initialization cached in `FightResource.fighter_list`, but provide a way to reload in tests.

### Phase 4 — Insert Port Component During Spawn

File: `gameSrc/src/systems/client/in_game.rs`

1. Keep `spawn_fighter()` receiving `player_controller_port: PlayerControllerPort`, passed by value from `spawn_queue()`.
2. Insert `player_controller_port` into `commands.spawn(...)`.
3. Do not insert `PlayerControllerPort::default()`. Require the actual key from `port_player_map`.
4. Example initial bundle:
   ```rust
   commands.spawn((
       Node::default(),
       bucket_sprite,
       fighter,
       player_controller_port,
       Transform::from_xyz(spawn_coords.x, spawn_coords.y, spawn_coords.z),
   ));
   ```
   Existing `.insert(Transform...)` can remain; it is unrelated cleanup.
5. If `ControlledBy` was chosen, insert `ControlledBy(player_controller_port)`.
6. Preserve all existing `Fighter`, `Sprite`, `Node`, `Transform`, asset-server, spawn-coordinate, and bucket-sprite behavior unless separately requested.
7. `Sprite::from_image`, `asset_server`, `window`, `generate_spawn_coords`, and `Transform` do not affect port routing.

### Phase 5 — Route Input by `PlayerControllerPort`

File preferred: `gameSrc/src/systems/inputs/input.rs`

1. Remove the duplicate `InGamePlugin::input_handler()` registration or leave it disabled.
2. Replace current `Query<(&Name, &Gamepad)>`-only controller processing with controller iteration plus fighter query.
3. Example query shape:
   ```rust
   let mut fighters: Query<
       (&PlayerControllerPort, &mut Transform),
       With<Fighter>,
   >;
   ```
   Replace `&mut Transform` with `&mut Fighter`, movement components, attack components, or `&mut FighterInput` depending on intended input. Do not invent movement mapping unless separately specified.
4. Replace `par_iter()` with serial `iter()` / `iter_mut()`. Fighter mutation cannot happen inside `par_iter().for_each(...)`.
5. For each controller:
   1. Get `controller_id`; on error log and `continue`.
   2. Find `player_port` in `local_input_resource.controller_to_port_map`; if absent, `continue`.
   3. Find spawned fighter whose `PlayerControllerPort` equals `player_port`.
   4. If no fighter has that port, `continue`, optionally `debug!`.
   5. Apply this controller’s state only to that fighter.
6. Matching sketch:
   ```rust
   let Some(mut fighter_for_port) = fighters
       .iter_mut()
       .find(|(fighter_port, _)| *fighter_port == player_port)
   else { continue; };
   ```
   Adjust patterns for `&PlayerControllerPort` vs `&&PlayerControllerPort`, query shape, and `Mut<T>`.
7. Buttons currently recognized in scaffolding:
   - North
   - East
   - South
   - West
   - LeftTrigger
   - RightTrigger
   - LeftTrigger2
   - RightTrigger2
8. Sticks currently read:
   - `GamepadAxis::LeftStickX`
   - `GamepadAxis::LeftStickY`
   - `GamepadAxis::RightStickX`
   - `GamepadAxis::RightStickY`
9. Map those buttons/sticks to gameplay only once target components are known. At minimum, replace log-only `local_controller_input()` calls with per-fighter dispatch proven by test.
10. Reuse `local_controller_input()` if possible, but change `player_port` from nothing/`Option<&PlayerControllerPort>` to cloned `PlayerControllerPort`, or redesign signature:
    ```rust
    fn local_controller_input(
        gamepad: &Gamepad,
        controller_id: String,
        player_port: PlayerControllerPort,
        fighter: /* matching fighter components */,
    )
    ```
11. `controller_id` can be moved into called function; clone only if still needed.
12. `local_lobby.hosted_locally`:
    - `true`: execute local per-port dispatch.
    - `false`: return early with warning, or route to explicitly implemented remote message path.
    - Do **not** `todo!()`, which panics.
13. Fix current `gamepad_reader::InputReader`, `get_controller_id`, and `local_controller_input` compile errors in `inputs/input.rs`.
14. Keep `detect_connected_gamepads()` responsible for controller→port registration; do not independently reassign ports inside per-frame input dispatch.
15. Keep `GameState::InMatch` run condition.

### Phase 6 — Reconcile `ServerResource`, Lobby, and Controller Ports

Goal: spawned `PlayerControllerPort` values must match `LocalInputResource.controller_to_port_map` values for controllers intended to control them.

#### Minimum port tagging

No lobby changes are strictly required if externally populated `port_player_map` keys are correct. Spawning currently creates one fighter for every occupied key.

#### Local multiplayer per port

1. Add `PlayerConnectionMessage`s to create `Player`s on intended `PlayerControllerPort`s.
   - `ServerResource::add_player_to_available_port()` can choose first available, but it cannot target a specific port; add a `add_player_to_port(port, ...)` helper if needed.
   - Currently `CreateLobby` adds only one local `Player`.
   - Preserve `PlayerConnectionType::Local`, `Host`, etc.; current `add_player_to_available_port()` has `todo!()` for `Host` and `Unconnected`, which would panic if used.
2. `port_player_map[port].is_some()` must be true for ports expected to spawn.
3. `LocalInputResource.controller_to_port_map[controller_id] == port` must hold for controller(s) expected to control `port`.
4. Make `detect_connected_gamepads()` use lobby/server port assignment when required, rather than only `connected_player_ports`.
   - Currently first detected controller gets `One`, second `Two`, etc. based on physical detection order.
   - Requirement says a specific port per fighter, not necessarily physical detection order; choose policy explicitly.
5. Add a `Player` at `PlayerControllerPort::One`, `Two`, etc. for local players.
6. Replace hardcoded `PlayerControllerPort::One` in lobby `PlayerCharacterChangeMessage`s with actual port per player if per-port character selection is in scope.
7. Selected `Fighter` per `Player` can then be preserved by `initialize_match()`; `None` uses random fighter per port.
8. `connected_player_ports`, `local_ports`, `remote_ports`, and `port_player_map` should remain synchronized according to one explicit registration policy.
9. Recognize `get_controller_id()` only distinguishes model/vendor IDs, not serial number. Two identical controller models may collide. Fix controller identity separately if true per-device multiplayer requires it.

### Phase 7 — Match Lifecycle and Spawn Reliability

1. At `MatchState::Uninitialized` entry to `GameState::MatchStarting`, clear stale `spawn_queue`.
2. Despawn previous `With<Fighter>` entities before spawning replacements.
   - Do not accidentally despawn unrelated `Node`s or UI.
   - If `Fighter` also has `PlayerControllerPort`, filtering `With<Fighter>` is sufficient for spawned fighters.
3. Reset `MatchState::Uninitialized`, `MatchState::Initializing`, `MatchState::InProgress`, or `MatchState::Completed` correctly:
   - currently only `Uninitialized` triggers `initialize_match()`;
   - currently no rematch reset path is implemented.
4. On match start, prefer `MatchState::Initializing`, then `InProgress` after requests are queued, then `InProgress` after spawning if a distinct “all spawned” check is implemented.
5. Prevent duplicate `(port, fighter)` requests.
   - `port_player_map` keys are unique, but verify repeated `MatchStarting` transitions do not append duplicates.
   - Check no entity already has `PlayerControllerPort::X` before spawning, or track entities.
6. Optional `spawned_fighters: HashMap<PlayerControllerPort, Entity>` in `FightResource`.
   - Useful for respawn/rematch, despawn, per-port lookup, debug UI.
   - Input can use ECS query instead; not required for this task.
7. Consider replacing one-per-frame `spawn_queue()` with draining:
   ```rust
   while let Some((port, fighter)) = fight_resource.spawn_queue.pop_front() {
       Self::spawn_fighter(fighter, &mut commands, &asset_server, &window, port);
   }
   ```
   Adjust `Commands`, `AssetServer`, `Single<&Window>`, and `Single` unwrapping to actual project patterns. Not required if one-per-frame is intentional.
8. Consider deterministic spawn order by sorting ports. `HashMap` iteration order is not stable. Port ownership does not require order, but tests should not rely on order.
9. On match end, despawn `With<Fighter>`, clear per-port input-derived state if any, reset match state. Only scope expansion; not required for attaching ports.
10. Do not reset or discard unrelated lobby `selected_fighter` values unless intended.

### Phase 8 — Separate Rendering Review

Do not bundle these into port routing unless tests show they are required.

1. Determine whether `Fighter` is intended as `Sprite` world entity or `Node` UI entity. Current spawn includes both `Node` and `Sprite`.
2. If world-space fighter rendering is intended, remove `Node` and verify `Sprite`, `Transform`, `GlobalTransform`, `Visibility`, camera, and `Sprite` requirements in Bevy `0.20.1`.
3. Determine coordinate units. `generate_spawn_coords()` currently uses window pixels and `x_max = width / 4`, `x_min = -x_max`, `y_max = height / 4`, `y_min = -y_max`, while sprite `Transform`s are normally world units.
4. Determine sprite selection. Bucket sprite randomness currently uses `rngeesus::generate_rand_i8(1, 2)`, with fallback on unexpected value.
5. `_ =>` fallback in `generate_rand_i8(1, 2)` matching `1` and `2`, with extra `_` log, is harmless defensive coding but unreachable if `rngeesus::generate_rand_i8` behaves correctly.
6. `InGamePlugin`, `InGameUi`, `MatchState`, `FighterState`, etc. need no changes for controller-port tagging.

---

## Concrete Patch Checklist

### `gameSrc/src/systems/inputs/controller_port.rs`

- [ ] Add `Component` derive to `PlayerControllerPort`, or create `ControlledBy`.
- [ ] Keep `PlayerControllerPort::i8_to_port`, `EnumIter`, `repr(i8)`, and existing variants unchanged.
- [ ] Add component construction test.

### `gameSrc/src/systems/client/in_game.rs`

- [ ] Change `initialize_match()` iteration to retain `port`.
- [ ] Pair `fighter` with `port.clone()` in `Some`.
- [ ] Pair random `Fighter` with `port.clone()` in `None`.
- [ ] Ensure `None` case pushes a spawn request.
- [ ] Ensure empty ports are skipped.
- [ ] Optionally set `player.selected_fighter` on occupied players.
- [ ] Initialize `fighter_list`.
- [ ] Fix random fighter selection.
- [ ] Require `Some(fighter)`, `None`, multi-port, and empty-port tests.
- [ ] Insert `player_controller_port` into spawned bundle.
- [ ] Keep `Fighter` in spawned bundle.
- [ ] Preserve `Sprite`, `Transform`, `Node`, `AssetServer`, and spawn-coordinate behavior.
- [ ] Fix `spawn_queue` type mismatch.

### `gameSrc/src/systems/inputs/input.rs`

- [ ] Repair currently broken in-progress compile errors.
- [ ] Query `With<Fighter>` + `PlayerControllerPort`.
- [ ] Map `controller_id -> player_port`.
- [ ] Find fighter matching `player_port`.
- [ ] Apply only that controller’s input to only matching fighter.
- [ ] Replace `par_iter()` for mutable dispatch.
- [ ] Handle unknown/unmapped/no-fighter controller cases with `continue`, not panic.
- [ ] Replace `todo!()` remote branch with warning/return or implemented networking.
- [ ] Change `local_controller_input` `player_port` argument to `PlayerControllerPort`, not `Option<&PlayerControllerPort>`.
- [ ] Consolidate with `InGamePlugin::input_handler`; leave only one registered controller handler.

### `gameSrc/src/systems/client/in_game.rs` or `inputs/input.rs`

- [ ] Remove duplicate input-handler registration/system after canonical dispatch exists.
- [ ] Remove `handle_local_input()` scaffolding.
- [ ] Leave `InGamePlugin::spawn_queue` + `spawn_fighter` responsible only for spawning.

### Lobby and server, only for multi-port scope

- [ ] Add `Player`s on intended ports.
- [ ] Replace hardcoded `PlayerControllerPort::One` with actual per-port `PlayerControllerPort`.
- [ ] Reconcile controller→port mapping with `port_player_map`.
- [ ] Ensure `local_ports` / `remote_ports` match actual connections.
- [ ] Consider per-port `Fighter` selection.
- [ ] Consider controller uniqueness beyond vendor+product ID.

### Lifecycle

- [ ] Clear `spawn_queue`.
- [ ] Despawn old `With<Fighter>` entities on rematch/reset.
- [ ] Reset `MatchState`.
- [ ] Prevent duplicate per-port fighters.
- [ ] Consider draining `spawn_queue`.
- [ ] Consider `spawned_fighters` map.

---

## Required Tests

### `initialize_match()`

1. Empty `port_player_map` produces no spawn requests.
2. `None` ports produce no spawn requests.
3. One occupied port produces one `(that_port, fighter)`.
4. `Player.selected_fighter == Some(fighter)` preserves `fighter`.
5. `Player.selected_fighter == Some(fighter)` preserves `port`.
6. Multiple occupied ports produce one correctly paired request per port.
7. Occupied `PlayerControllerPort::One` does not accidentally spawn `PlayerControllerPort::One` for another key.
8. Occupied `PlayerControllerPort::Two`, `Three`, etc. retain their original key.
9. Empty ports are skipped.
10. `Player.selected_fighter == None` produces a spawn request.
11. `Player.selected_fighter == None` receives a `Fighter`.
12. `Player.selected_fighter == None` receives a valid `Fighter` from `fighter_list`.
13. `Player.selected_fighter == None` keeps original `port`.
14. `Player.selected_fighter == None` optionally writes back `Some(random_fighter)` only on `Some` player entries.
15. Random fallback panic cases are avoided when `fighter_list` has valid data.
16. Random fallback cannot choose an absent key.
17. No queue entries are added for players outside `port_player_map`.
18. Existing `fighter_list` is reused or loaded exactly as intended.
19. Existing `spawn_queue` contents are either preserved intentionally or cleared at match start.

### `spawn_fighter()`

1. Spawned entity contains `Fighter`.
2. Spawned entity contains `PlayerControllerPort` or `ControlledBy`.
3. Spawned entity port equals passed `player_controller_port`.
4. `PlayerControllerPort::One` on one entity does not affect `PlayerControllerPort::Two`.
5. Port component is not replaced with `PlayerControllerPort::default()`.
6. `Fighter` value passed in is preserved.
7. `Transform`, `Sprite`, `Node`, `GlobalTransform`, `Visibility`, and `AssetServer` behavior remains compatible.
8. Spawn request passes port unchanged through `spawn_queue()`.

### Input Routing

1. Controller mapped to `PlayerControllerPort::Two` targets only fighter tagged `PlayerControllerPort::Two`.
2. Other fighters remain unchanged.
3. Controller mapped to `PlayerControllerPort::One` cannot target `PlayerControllerPort::Two`.
4. Controller mapped to port with no fighter does nothing.
5. Unknown controller ID does nothing.
6. Connected but unmapped controller does nothing.
7. Mapped controller for empty lobby port does nothing.
8. One controller cannot drive multiple fighters unless explicitly intended.
9. Two controllers on different ports drive disjoint fighters.
10. Two controllers on different ports do not overwrite each other.
11. Button presses are read from the controller for the matching port.
12. Left-stick and right-stick axes are read from the controller for the matching port.
13. `local_lobby.hosted_locally == true` uses local dispatch.
14. `local_lobby.hosted_locally == false` does not panic.
15. No duplicate input handling occurs because only one controller system is registered.

### Lifecycle

1. Two occupied ports spawn two fighters.
2. N occupied ports eventually spawn N fighters.
3. Current one-per-frame behavior eventually spawns all if not draining.
4. No duplicates on repeated `MatchStarting`.
5. Rematch removes old `With<Fighter>` entities.
6. Rematch restores `MatchState::Uninitialized`.
7. Rematch clears pending `spawn_queue`.
8. Match end leaves no stale per-port entities if cleanup is implemented.

### Regression Checks

Run:

```bash
cd gameSrc
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

At minimum, run `cargo check`, `cargo test`, `cargo fmt`, and relevant `in_game`, `inputs`, `server_resource`, and `lobby_client` tests.

---

## Acceptance Criteria for Phase 1

- [ ] Every occupied `port_player_map` key creates one `Fighter` spawn request.
- [ ] `Some(player.selected_fighter)` uses that player’s `Fighter`.
- [ ] `None(player.selected_fighter)` uses a valid random `Fighter`, not nothing.
- [ ] `Fighter` + `PlayerControllerPort` are attached to the same spawned entity.
- [ ] `PlayerControllerPort` value equals original `port_player_map` key.
- [ ] Empty ports produce no fighter.
- [ ] No `Fighter`-only `push_back` remains.
- [ ] `spawn_fighter()` no longer has unused `player_controller_port`.
- [ ] Existing unrelated rendering/layout behavior is untouched.
- [ ] Currently broken `cargo check` errors are resolved or clearly separated as pre-existing in-progress issues.
- [ ] `cargo test` passes.

## Acceptance Criteria for Full Per-Port Control

- [ ] One controller → one `PlayerControllerPort`.
- [ ] One `PlayerControllerPort` → at most one spawned `Fighter`.
- [ ] Physical controller mapped to port `P` drives only fighter tagged `P`.
- [ ] Lobby has a `Player` on every intended port.
- [ ] Fighter selection per port uses `Player.selected_fighter` or random fallback.
- [ ] Controller registration and lobby port registration agree.
- [ ] Only one controller dispatch system is active.
- [ ] `hosted_locally` local play works.
- [ ] Remote play is explicitly implemented or cleanly returns unsupported without panic.
- [ ] Match restart does not duplicate or leave stale per-port fighters.
- [ ] All tests in “Required Tests” pass.

---

## Suggested Order

1. **Fix build baseline.**
2. **Add `Component`.**
3. **Fix `initialize_match()` + `spawn_fighter()`.**
4. **Add spawn/propagation unit tests.**
5. **Run `cargo check`, `cargo test`.**
6. **Consolidate input handler.**
7. **Route by matching `PlayerControllerPort`.**
8. **Add input routing tests.**
9. **Add per-port lobby registration and selection.**
10. **Add match reset/rematch cleanup.**
11. **Run full checks.**
12. **Separately review rendering/layout if still broken.**

Start with **Phase 1**, keeping rendering, remote networking, match-restart behavior, and lobby multiplayer out of scope until port tagging and local per-port routing are proven.

## Decisions to Confirm

1. **Component type:** `Component` on `PlayerControllerPort`, or wrapper `ControlledBy`. Recommendation: `Component` on `PlayerControllerPort` for minimum changes.
2. **Canonical input system:** `InputPlugin::controller_handler`, or in-game handler. Recommendation: `InputPlugin::controller_handler`.
3. **Scope:** port tagging only, or full per-port control. Recommendation: implement Phase 1 first, then local per-port control.
4. **Lobby scope:** one local player, or one `Player` per port. Required for controlling more than one fighter per local match.
5. **Fighter selection:** shared selection, or per-port `Fighter`. Both can work once `Player.selected_fighter` is populated per port.
6. **Random fallback policy:** spawn with random valid `Fighter`, spawn default, or skip. Current comment implies random valid `Fighter`.
7. **Rendering:** verify `Node` + `Sprite`; change rendering only in a separate task.
8. **Remote play:** leave explicitly unsupported, or implement networking separately.

