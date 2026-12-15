# Human Written note
all the below is the plan the ai told me about how to get everything hooked up. I've got no idea how good or bad it is but wanted to write down what it audited and take appropriate action from there.

Nico 12/9/2026



# Phase 1 - Make current port-tagged spawning correct (finish the original goal)
- ☑ Add port component/support on spawned fighter entity (PlayerControllerPort component).
- ☑ Push (PlayerControllerPort, Fighter) into spawn_queue.
- ☑ Spawn fighter with its port component attached.
- ☑ Route in-game input by player_port to the matching fighter.
- ☐ Replace None-selected-fighter panic with valid random fallback from FightResource.fighter_list.
- ☐ Add get_random_fighter_from_list() (or equivalent) that selects from actual loaded fighter IDs/values (no hardcoded 1..4 assumption beyond data).
- ☐ Decide/write-back policy for random fallback (player.selected_fighter = Some(...) only when mutating the real lobby entry is intended).
- ☐ Add tests: occupied port + selected fighter spawns tagged pair; occupied port + no selection spawns valid tagged pair; empty port spawns nothing; multiple ports preserve port/fighter pairing.
# Phase 2 - Make port ownership explicit and stable
- ☐ Define canonical source of truth for “which port belongs to which player/controller” (recommend: ServerResource.port_player_map for player slot ownership; LocalInputResource.controller_to_port_map for physical device binding).
- ☐ Add/confirm helper for assigning a player to a specific port (not only first available) when needed for local-multi.
- ☐ Ensure ports used by spawning (port_player_map keys) are the same ports controllers are mapped to.
- ☐ Fix initialize_port_mapping() off-by-one so configured max ports actually match available ports (including Port Sixteen if intended).
- ☐ Remove/guard panicking todo!() branches on connection types that can be reached.
# Phase 3 - Real per-controller control (local)
- ☐ Support creating/registering players for ports beyond Port One (local multiplayer setup flow).
- ☐ Make lobby character selection port-aware (remove hardcoded PlayerControllerPort::One).
- ☐ Ensure controller detection assigns/matches intended lobby ports (or provide explicit port assignment UI/logic).
- ☐ Add tests for 2 controllers -> 2 ports -> 2 fighters (no cross-control, no duplicate control).
- ☐ Handle unmapped controller / no spawned fighter cases without panic/noise.
# Phase 4 - Lifecycle/reset robustness
- ☐ On match start: clear spawn_queue (and optionally assert no existing fighters for same ports).
- ☐ On rematch/reset: despawn existing With<Fighter> entities and reset MatchState appropriately.
- ☐ Prevent duplicate spawn requests/entities per port.
- ☐ Decide whether to drain spawn queue in one tick.
# Phase 5 - Cursor/input cleanup (related but separate from fighter spawning)
- ☐ Fix cursor spawn duplicate logic (only spawn when port not already present).
- ☐ Fix cursor message handling to continue (not return) when a cursor is missing.
- ☐ Implement or safely disable cursor accept/despawn-unconnected paths (no todo!() in runtime input flow).
- ☐ Reduce per-frame “no gamepads detected” warning spam.
# Phase 6 - Deferred / confirm before doing
- ☐ Rendering/layout cleanup: decide whether fighters should be Sprite world entities (and whether Node belongs).
- ☐ Remote/networked input path (currently not fully supported; keep non-panicking).
- ☐ Controller uniqueness beyond vendor+product ID.
- ☐ General warning/dead-code cleanup after behavior stabilizes.

# Suggested next implementation order (minimal, safe)
1. Fix initialize_match() None-fighter panic + random fallback (completes the original Phase 1 behavior).
2. Add unit/ECS tests for spawn pairing/fallback (locks in the port propagation contract).
3. Fix local-lobby hosted/sync semantics (hosted_locally / sync) so local lobby state isn’t overwritten by default lobby.
4. Make local multi-port player creation + character selection port-aware (needed for “a specific port per fighter” in practice).
5. Then tackle cursor duplicate/despawn cleanup and lifecycle/reset.

# Decisions to confirm (would change the TODO)
- Fallback when a player has no selected fighter: random valid fighter from loaded fighter list (recommended), default fighter, or block match start.
- Scope now: “spawn fighters tagged with correct ports” only, or full “physical controller X drives port X’s fighter” local multiplayer.
- Port assignment policy for controllers: first-available by detection order, or explicit mapping to lobby/player ports.
- Local multiplayer setup: auto-create players for detected controllers, or require explicit lobby join/add-player actions per port.
- Rematch behavior: keep selected fighters and respawn, or reset selections/state.
Plan · Big Pickle · 8m 32s · 53.7 tok/s
