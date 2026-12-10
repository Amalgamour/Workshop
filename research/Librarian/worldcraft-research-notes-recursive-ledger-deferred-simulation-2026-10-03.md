# Worldcraft Research Notes — Recursive Ledger World and Deferred Simulation

date: 2026-10-03  
state: research notes  
status: exploratory, not locked law  
topic: recursive hex-prism addressing, carve, ledger physics, multi-scale simulation, deferred events

## Purpose

Capture the current exploration of Worldcraft as a ledger-based world whose geometry, simulation, damage, and scheduling can operate at multiple nested scales.

This is not final implementation law.

It preserves the reasoning, possible consequences, and open research questions so the work can be returned to later without relying on memory.

---

# User Research Notes

## 1. Recursive hex-prism world

The world is built from recursively nested hexagonal prisms.

At one scale, the next-size prism is composed from:

- 7 whole prisms,
- 6 intersection prisms at approximately one-third volume each,
- stacked across 3 vertical layers.

This gives a physical volume relationship of:

- horizontal equivalent volume: `7 + (6 × 1/3) = 9`
- height scale: `×3`
- total volume scale: `9 × 3 = 27`

So the next scale has approximately **27× the volume** of the smaller prism.

However, the number of addressable spatial regions is different from the volume multiple.

Each horizontal layer contains:

- 1 center,
- 6 middle-ring locations,
- 6 outer/intersection locations,

for **13 addressable regions per layer**.

Across three layers, this creates **39 active spatial addresses** inside the next larger prism.

---

## 2. Binary-friendly address blocks

The address ranges are intentionally not packed contiguously.

The current idea is to place each horizontal layer inside a 16-value block:

- first layer: `00–15`
- second layer: `16–31`
- third layer: `32–47`

The intent is that local position can align to a 4-bit seat range while layer or larger addressing semantics remain explicit.

The centers of the three layers are intentionally aligned at approximately:

- `01`
- `16`
- `32`

The remaining unused values are not automatically waste.

**Missing is a valid field.**

Unused or non-geometric values may remain meaningful semantic space rather than being forced into physical locations.

---

## 3. Spiral ordering

Within each layer, positions can be deterministically ordered.

The current idea:

- center first,
- then move outward,
- begin at approximately 12:00,
- proceed clockwise.

Because the geometry and ordering are known ahead of time, the address itself can locate a region without requiring arbitrary XYZ coordinates as the primary truth.

A two-digit axis can represent one scale.

Another axis can be added for each scale upward or downward.

Conceptually:

`AA.BB.CC.DD`

Each axis identifies a nested seat within its parent scale.

The address therefore becomes both:

- identity,
- and a walk through scale.

---

## 4. Address as spatial identity

Given:

- a known root,
- scale,
- recursive geometry,
- and a sequence of seat addresses,

the engine can derive where something exists in 3D space.

XYZ can therefore become a calculated or presentation value rather than the primary authority.

This also gives hierarchy directly:

- full address = precise local identity,
- prefix = ancestor region,
- shorter prefix = larger-scale region.

A location can therefore be resolved at different depths without changing its underlying identity.

---

## 5. Multi-scale representation

The same world can be represented differently depending on required resolution.

A distant mountain may only need a few coarse-scale prisms.

Closer views can resolve smaller nested prisms.

Fine-scale detail is only required where detail matters.

The mountain does not need millions of active vertices simply to exist at distance.

Its identity remains the same while representation depth changes.

This suggests:

**distance changes resolution, not world identity.**

---

## 6. Carve as negative space / mesh replacement

Carve is intended as a way to replace or avoid conventional destructible mesh workflows.

A large object can remain one logical object while containing nested removed or modified regions.

Examples:

- shave material from a cliff,
- remove approximately 1 m³,
- resolve finer detail using smaller nested prisms,
- create tunnels,
- remove boulders,
- form cavities,
- create destruction without fragmenting the whole object into independent mesh pieces.

The world object remains stable while local geometry changes.

---

## 7. Volume becomes simple to estimate

Because each prism at a known scale has a known volume, removing or adding material becomes discrete accounting.

Conceptually:

`remaining volume = base occupied volume - removed nested volume`

This can simplify calculations such as:

- material removed,
- remaining mass,
- mining yield,
- capacity,
- displaced volume,
- structural percentage,
- excavation amount,
- resource accounting.

The engine does not always need expensive arbitrary mesh-volume calculations.

Known recursive pieces can be counted instead.

---

## 8. Localized damage as ledger state

Damage does not have to immediately force a full geometric or physical solve.

A ledger entry can record:

- location,
- damage amount,
- source,
- material change,
- impact energy,
- carve,
- or other local state.

The damaged object can accumulate this information.

A tree, for example, could store multiple sources of damage.

Its aggregate state may eventually cross a threshold.

Crossing that threshold does not necessarily mean the event must happen immediately.

---

## 9. Record now, resolve later

The world can separate:

**recording what happened**

from

**resolving all consequences of what happened**

A cheap ledger write may occur immediately.

A more expensive simulation can be deferred until required.

Possible reasons to resolve immediately:

- player presence,
- active combat,
- direct observation,
- gameplay-critical dependency.

Possible reasons to defer:

- distant location,
- dormant object,
- no current observer,
- low simulation importance.

This allows the world to contain unresolved truth.

---

## 10. Event possibility versus event execution

Reaching a threshold does not mean an event must immediately occur.

Instead:

`inactive -> eligible -> resolved`

Examples:

- a roof becomes eligible to collapse,
- a damaged tree becomes eligible to fall,
- a fire becomes eligible to spread,
- water becomes eligible to move,
- a storm effect becomes eligible to trigger,
- magic becomes eligible to propagate.

The system records that the conditions exist.

Execution can occur later.

---

## 11. Opportunistic random pings

One explored idea is to use low-load periods for random spatial probes.

A random vector or location ping could inspect a region within a bounded radius, such as approximately 500 m.

If the ping intersects an object or region with eligible unresolved state, the relevant system can advance.

For example:

- a weakened roof may finally collapse,
- fire may advance,
- water may move,
- vegetation may grow,
- decay may occur,
- a magic effect may propagate.

The ping is not necessarily the cause.

The existing ledger state created the possibility.

The ping is a trigger or scheduling opportunity.

---

## 12. Load smoothing

The engine can prioritize work by urgency instead of simulating everything at the same cadence.

A possible hierarchy:

1. critical work,
2. active player-local simulation,
3. required scheduled updates,
4. nearby or dependency-driven updates,
5. opportunistic latent-world work during spare compute.

Systems can sleep when nothing requires them.

Different scales can also run at different cadences.

Large-scale systems may update slowly.

Local active systems may update frequently.

The goal is to smooth compute use over time instead of waiting for large simultaneous update spikes.

---

## 13. Different scales can do different jobs

The entire simulation does not need to operate at one meter-scale resolution.

Different layers of the recursive world can support different responsibilities.

Possible examples:

- coarse terrain mass,
- region-level economics,
- broad weather,
- strategic movement,
- aggregate ecology,
- local physics,
- local destruction,
- detailed combat,
- fine carving.

The smaller scale does not automatically replace the larger scale.

Multiple scales can coexist and contribute different kinds of truth.

---

## 14. QA implications

A ledger-based recursive world may reduce dependence on multiple independent representations of the same thing.

Traditional engines often maintain separate:

- render meshes,
- collision meshes,
- physics objects,
- navigation surfaces,
- LOD meshes,
- destruction meshes,
- network state.

These can disagree.

Worldcraft explores whether more of these can become derived views or behaviors from a shared canonical world identity.

The goal is not necessarily to eliminate specialized systems.

The goal is to reduce the number of competing sources of truth.

---

# Model Additions / Overflow

The following ideas were added by the model during discussion. They are not direct user-authored design decisions and should be treated as research prompts, not standing law.

## A. Local complexity instead of global fragmentation

A useful framing is:

**damage changes local resolution, not global identity.**

If a mountain or structure remains one logical object while only damaged regions resolve to finer nested addresses, destructive detail may remain local rather than forcing the entire object into a higher-complexity representation.

This may help limit representation growth after damage.

---

## B. Known geometry may support cheap physical approximations

If a prism's volume is known, and material density or occupancy is known, some physical properties may be estimated from:

`known volume × material property × occupancy fraction`

Possible uses:

- approximate mass,
- mining yield,
- buoyancy,
- resource content,
- structural load,
- thermal capacity,
- displacement.

This does not remove the need for higher-order physics where needed.

It may allow expensive physics to be deferred to the subset of cases that actually require it.

---

## C. Prefixes may provide cheap spatial containment

If sequence addresses are hierarchical, then shared prefixes may provide direct ancestry information.

This could support queries such as:

- all children under a region,
- all claims under a mountain,
- all active objects in a parent cell,
- all damage below a given scale.

This may reduce the need for some broad geometric searches.

This needs testing against actual neighbor and overlap rules.

---

## D. Event scheduling can be generic while domain logic remains local

The opportunistic ping system could remain domain-agnostic.

The scheduler may only identify:

> this location/system gets an opportunity to advance.

The affected object or subsystem then interprets its own ledger state.

This may allow one scheduling mechanism to service:

- structural failure,
- fire,
- water,
- weather,
- ecology,
- decay,
- magic,
- resource changes.

The scheduler need not know the domain-specific rule.

---

## E. Randomness should be reconstructable

If random pings materially affect world history, debugging and multiplayer consistency may require one of:

- deterministic seeded random streams,
- recorded ping events,
- recorded resulting state changes,
- or another reproducible scheduling mechanism.

The player can experience unpredictability while QA retains reconstructability.

---

## F. World state can contain latent consequences

A potentially useful concept is:

**the world can know more than it is currently simulating.**

A ledger can contain enough information to establish that an event is possible without requiring the engine to immediately solve the event.

This may be a core distinction between world truth and simulation work.

---

## G. Compute budgeting may become part of world design

Instead of treating spare compute as unused capacity, Worldcraft could use slack to reduce latent work.

A scheduler could maintain a queue or probability field of eligible low-priority work.

This suggests a future research question:

Can simulation load be made statistically smoother by continuously spending spare compute on deferred state?

---

## H. A 2D turn-based game is a strong first testbed

A turn-based or Civ-like 2D game may provide a low-cost environment for testing:

- recursive addressing,
- multiple scales,
- sleeping/waking,
- ledger claims,
- terrain mutation,
- deterministic state,
- event eligibility,
- opportunistic updates,
- save/load,
- long-running world evolution.

This allows the simulation model to be tested before real-time rendering and collision complexity dominate the work.

---

# Open Research Questions

1. What is the exact canonical seat numbering for a 16-slot layer block?
2. Which values remain geometric, Missing, reserved, or semantic?
3. How are the three vertical layers encoded at the bit level?
4. Does each scale use the same field width?
5. How should scale depth be represented?
6. How are cross-parent neighbors computed?
7. How do intersection prisms affect ownership and adjacency?
8. What is the exact relationship between CarveClaim and canonical spatial identity?
9. How are partial material fills represented?
10. When does deferred state require immediate resolution?
11. How are event dependencies propagated?
12. How are random pings made deterministic or auditable?
13. How are multiple simultaneous claims reconciled?
14. How does aggregation work when moving from fine state to coarse state?
15. How is coarse state refined without inventing fine detail?
16. What systems should update by cadence versus dependency versus opportunistic ping?
17. How are performance benefits measured against a conventional spatial engine?
18. How does the address system behave under very deep scale nesting?
19. How much ledger growth occurs in a heavily modified world?
20. What pruning or compaction rules preserve why without accumulating unlimited state?

---

# Model Opinion

The strongest part of this research direction is not any single optimization.

It is that several traditionally separate engine problems may be able to share one primitive:

**recursive canonical spatial identity plus ledgered difference.**

If that primitive holds, then:

- LOD,
- destruction,
- persistence,
- localized damage,
- resource accounting,
- sleeping simulation,
- event scheduling,
- and world history

may become related operations instead of isolated subsystems.

That is potentially more important than whether an early Worldcraft renderer is faster than a mature commercial engine.

The main risk is that the apparent simplicity at the high level may hide difficult edge cases in adjacency, intersection ownership, refinement/coarsening, physics accuracy, and ledger growth.

For that reason, the current research direction appears strongest when tested through narrow invariants rather than by attempting the full engine at once.

A 2D turn-based world is likely a good next proving ground because it can test the ledger and multi-scale simulation ideas without requiring the rendering stack to succeed at the same time.

The most promising conceptual statement from this discussion is:

**Record truth at the scale required. Resolve consequences only when they are required.**

If that principle survives implementation, it could become one of the core operating ideas of Worldcraft.
