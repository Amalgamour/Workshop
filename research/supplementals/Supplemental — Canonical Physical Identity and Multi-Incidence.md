# SUPPLEMENTAL — CANONICAL PHYSICAL IDENTITY AND MULTI-INCIDENCE

## Status

**Working architectural direction — preserve and attack in subsequent Colab passes.**

The exact flower enumeration revealed that multiple valid recursive walks can resolve to the same physical can/hex. This should not currently be treated as a defect.

It appears consistent with the flower geometry: some physical locations exist at intersections of multiple recursive constructions and therefore naturally possess multiple valid structural paths.

This requires Worldcraft to formally separate **route identity** from **physical identity**.

---

## Core Principle

> **Seqaddr tells Worldcraft how it got there. A canonical key tells Worldcraft what “there” actually is.**

Multiple structural descriptions may legitimately resolve to one physical identity.

Conceptually:

```text
Walk A ─┐
Walk B ─┼────► Canonical CellKey ────► authoritative state
Walk C ─┘
```

The walks are not necessarily redundant.

They represent distinct structural incidences of the same physical cell.

Authoritative world truth, however, must exist only once.

---

## Two Classes of Canonical Identity

Worldcraft currently appears to require at least two canonical physical identities.

### CellKey

Identifies one exact physical can/hex independently of the recursive walk used to reach it.

```text
WalkPath
    │
    ▼
canonicalize
    │
    ▼
CellKey
```

Several WalkPaths MAY resolve to the same CellKey.

### WellKey

Identifies one exact physical dimple/junction independently of which can and slot were used to reach it.

```text
(can A, slot 1) ─┐
(can B, slot 3) ─┼────► WellKey
(can C, slot 5) ─┘
```

Several incidences MAY resolve to the same WellKey.

This produces an important symmetry:

```text
many walks          → one CellKey
many can/slot views → one WellKey
```

Worldcraft therefore permits multiple structural descriptions of one physical identity.

---

## Canonicalization Boundary

A potentially important kernel boundary is emerging:

```text
EVENT
  │
  ▼
SEQADDR WALK
  │
  ▼
STRUCTURAL INCIDENCE
  │
  ▼
CANONICALIZE
  │
  ├────► CellKey
  │
  └────► WellKey
           │
           ▼
   AUTHORITATIVE WORLD TRUTH
```

Seqaddr remains the deterministic structural routing mechanism.

Canonicalization prevents different legal routes from accidentally creating different versions of the same physical world location.

This distinction must remain explicit.

---

## Authority Rule

> **Route by path. Author by canonical physical identity.**

A WalkPath MUST NOT independently own physical truth merely because it can reach a location.

Before authoritative state is read or written, the route must resolve to the appropriate canonical physical identity.

Therefore:

```text
Walk A ─┐
Walk B ─┼──► CellKey X ──► ONE authoritative state
Walk C ─┘
```

must never become:

```text
Walk A ─► State X1
Walk B ─► State X2
Walk C ─► State X3
```

for one physical cell.

The same rule applies to wells.

---

## Multi-Incidence Is Potentially Useful Information

Canonicalization must not automatically erase the fact that multiple structural routes meet at a location.

Those routes may describe genuine topology.

A canonical physical cell may participate in several structural incidences:

```text
              Walk B
                │
                ▼
Walk A ─────► CELL X ◄───── Walk C
```

This could eventually matter for:

- event traversal;
- structural propagation;
- movement;
- damage;
- fluids;
- support/load propagation;
- neighboring flower relationships;
- world mutation.

However, Worldcraft should NOT store incidence lists merely because they are convenient.

If incidence can be deterministically derived from the flower mathematics, it should be calculated.

This preserves the existing architectural principle:

> **Store truth. Calculate structure. Derive presentation.**

---

## Relationship to Leader

Canonical identity is especially important for Leader inheritance.

If three WalkPaths resolve to one physical CellKey, they must not independently resolve or author competing Leaders for the same physical location.

The desired flow is:

```text
WalkPath
   │
   ▼
CellKey
   │
   ▼
local authored state?
   │
   ├── YES → resolve local truth
   │
   └── NO  → resolve inherited Leader truth
```

Thus canonicalization occurs before authoritative physical truth is allowed to diverge.

---

## Relationship to REF

Do not collapse these concepts.

```text
WalkPath ≠ CellKey ≠ WellKey ≠ REF
```

Current working meanings:

**WalkPath**  
How the recursive structure reached a location.

**CellKey**  
Which exact physical can/hex that route represents.

**WellKey**  
Which exact physical dimple/junction exists at a boundary.

**REF**  
Which persistent logical/entity identity exists or participates there.

A moving object may preserve REF while changing its physical participation.

A CellKey or WellKey identifies physical world structure, not persistent entity identity.

---

## Required Canonicalization Properties

Future implementations should prove at least the following.

### 1. Path Convergence

All legal WalkPaths representing the same physical cell must produce exactly the same CellKey.

```text
physical(A) = physical(B)
        ⇒
CellKey(A) = CellKey(B)
```

### 2. No False Merge

Physically distinct cells must never canonicalize to the same CellKey.

```text
physical(A) ≠ physical(B)
        ⇒
CellKey(A) ≠ CellKey(B)
```

### 3. Well Convergence

All legal `(cell, slot)` incidences representing the same physical dimple must produce exactly the same WellKey.

### 4. No False Well Merge

Distinct physical dimples must never share a WellKey.

### 5. Route Independence of Truth

Every valid route to one canonical physical identity must resolve identical authoritative world truth.

### 6. Exactness

Canonicalization must not depend on floating-point epsilon comparison.

The desired result is:

```text
different histories
      │
      ▼
exact normalization
      │
      ▼
bit-identical canonical key
```

---

## Required Torture Test

Generate recursive flowers at increasing depths.

Record every generated WalkPath and its exact physical location.

Group physically identical locations using exact reference mathematics.

Then canonicalize every path independently.

For each depth verify:

```text
equivalent physical locations
        =
equivalent canonical keys
```

with:

- zero missed merges;
- zero false merges;
- zero route-dependent authoritative results.

Repeat independently for WellKey using all `(cell, slot)` incidences.

Scale testing aggressively.

The fact that increasing flower depth produces increasing numbers of alternate paths is useful rather than problematic: it provides a naturally hostile test set for canonicalization.

---

## Important Research Constraint

Do NOT “solve” multi-path cells by arbitrarily selecting one preferred recursive parent unless the mathematics proves that such a reduction is necessary.

Multiple paths may be a real property of the Worldcraft topology.

Destroying that information prematurely could remove useful structural relationships.

Instead:

> **Preserve incidence. Canonicalize identity.**

---

## Architectural Consequence

This discovery strengthens rather than weakens the emerging Worldcraft model.

Seqaddr does not have to uniquely encode physical identity.

Its responsibility can remain narrow:

> **deterministic structural route**

Canonical keys have a separate responsibility:

> **exact physical identity**

REF has another:

> **persistent logical identity**

Leader has another:

> **inherited authoritative truth**

This keeps each primitive small.

The emerging separation is therefore:

```text
SEQADDR  → where/how do I walk?
CellKey  → which physical cell is this?
WellKey  → which physical junction is this?
Leader   → what truth is inherited here?
REF      → which persistent thing is this?
```

None needs to perform the others' job.

---

## Current Working Principle

> **Worldcraft may contain many valid ways to reach a place, but only one authoritative identity for the place itself.**

Multi-path is therefore not presently classified as duplication.

It is classified as **multi-incidence requiring exact canonical physical identity**.

Carry this forward as supplemental architecture and attempt to falsify it during the CellKey and WellKey proof stages.