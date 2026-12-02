# ADR 0002: Combat, stage and economy model (MVP)

- Status: Accepted
- Date: 2026-12-02

## Context

GDD 4.5 leaves several MVP questions open: stage shape, Scrap flow, active
skills, and the chapter-1 boss. The answers drive the domain model and data.

## Decisions

1. **Chapter 1 = 3 stages x 10 waves.** Each stage has its own lanes, slots and
   base HP (`stages.ron`). The ERD keys (`chapter`, `stage`, `best_wave`) map
   directly onto this shape.
2. **Scrap is one global balance.** Kills add to the same wallet used by the
   Base Hub; the battle starts from that wallet. Fuel and medkits are global
   too, matching `currency_balance`.
3. **Active skills are in the MVP**: Airstrike (area damage), Flare (slow),
   Barricade (stun). Definitions and cooldowns live in `skills.ron`.
4. **Chapter-1 boss is the Hollow Herald**, a new 3-phase boss in
   `zombies.ron`. The Hollow King stays reserved for chapter 5.
5. **Combat is hitscan at a fixed 30 Hz.** Damage = `base * K / (K + armor)`
   unless armor-piercing; `K` is `armor_softening` in `balance.ron`.
6. **Targeting strategies** follow `AttackMode`: Single (highest progress),
   Area (primary + splash), Chain (falloff per jump), Slow (all in range).
7. **Towers can be destroyed.** Spitters damage nearby towers; bloaters
   explode on death. Destroyed towers free their slot.
8. **Battles are deterministic.** No RNG is consumed in combat yet; the seed is
   stored for replays and will drive drops/events in Phase 4.

## Consequences

- `dp_balance_sim` runs stage 1-1..1-3 with a simple auto-pilot; current tuning:
  100% / 100% / 100% wins, with stage 3 finishing at low base HP.
- Skill damage is flat and tuned for chapter 1; later chapters need scaling.
- Multiple lanes are supported; spawn groups choose a lane in data.

## Alternatives considered

- One 30-wave stage: simpler, but rejected by the product owner.
- Per-run Scrap: tighter economy, but conflicts with the ERD and the chosen
  global balance.
- Hollow King as the chapter-1 boss: saves a data entry, but spoils the
  chapter-5 climax.
