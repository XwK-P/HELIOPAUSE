# 07 Vehicles

How Articles are joined into a rocket, a capsule or a probe, and which values, results and lines belong to the whole. The rules of [01](01-articles.md) hold for all of it. The numbers come from [check_families.py](checks/check_families.py).

## 7.1 Twelve families, fourteen kinds of part

The game design document asks for twelve families in Era I (GDD 11.2). Two of them hold two kinds of part. Each kind has a file, a schema and a count of blocks of its own, and both kinds of a family open together.

| Family | Kind of part | Id | Folder in `packs/base/families/` | Section | Open |
|---|---|---|---|---|---|
| Liquid engine | Engine | `base.liquid-engine` | `engine` | [03](03-liquid-engine.md) | first day |
| Tank and structure | Tank | `base.tank` | `tank` | [04](04-tank.md) | first day |
| | Section of the hull | `base.hull-section` | `structure` | 8.1 | first day |
| Guidance and avionics | Guidance unit | `base.guidance` | `guidance` | 8.2 | first day |
| Recovery | Parachute pack | `base.recovery` | `recovery` | 8.3 | first day |
| Instruments | Instrument | `base.instrument` | `instruments` | 9.5 | first day |
| Separation and fairing | Joint | `base.separation` | `separation` | 8.4 | Study |
| | Fairing | `base.fairing` | `fairing` | 8.5 | Study |
| Reaction control | Jets | `base.reaction-control` | `thrusters` | 8.6 | Study |
| Solid motor | Solid motor | `base.solid-motor` | `solid` | 8.7 | Study |
| Power | Power unit | `base.power` | `power` | 9.1 | Study |
| Communications | Radio | `base.communications` | `communications` | 9.2 | Study |
| Probe bus | Bus | `base.probe-bus` | `probe` | 9.3 | Study |
| Capsule and heat shield | Capsule | `base.capsule` | `capsule` | 9.4 | Study |

The Studies, what each needs from the Record, and the problem behind each stand in the campaign document ([CAM 2.3](../campaign/02-era-1-fire.md#23-studies)). A Study's file lists the ids it opens. Two Studies open a technology and not a family: `radioisotope-generator` inside `base.power` and `crew-cabin` inside `base.capsule`. Until then their names aren't on the Bench (2.9).

