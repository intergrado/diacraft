# diacraft-route

`diacraft-route` finds right-angle paths for connectors. A path goes round boxes and keeps clear of other connectors. The search
stops when its work budget runs out.

It is a layer-2 crate on the standard library alone. It knows nothing of a document, so it can move into craft-libs for the other
Craft apps. The engine decides which shapes are obstacles; this crate finds the route. The engine's second try of a connector
whose path meets a shape takes the router's way round (`crates/engine/src/draw/route/obstacle_detour.rs`), and the window's routing
preview calls it too.

## What it does

`route(&Obstacles, &Wires, &Request, &Settings, &mut Work) -> Outcome` takes:

- the boxes to go round (`Obstacle`: an id, a box, and whether level or upright legs may run through it);
- the legs of the other connectors (`Wire`: legs and the shapes their ends are glued to);
- two ends (`End`: a point, the ways it may leave, and the obstacle it stands on);
- the settings: clearance, stub, spacing, and the costs of a bend, a crossing, running near a wire and leaning against a flow.

It returns the corners of a route (`Outcome::Routed`), or `NoWay`, `OutOfWork` or a refusal in words.

A route leaves each end by a **stub** along a way the end allows, shortened when another box is nearer, and arrives against the
end's way. An end that may leave any way and stands on no box has no stub. A route enters no obstacle grown by the clearance unless the obstacle lets it through or is exempt. Its cost is its length
plus a cost for each bend, each wire leg crossed and each unit run too near a wire.

With no route at the full clearance, the search runs again at half, a quarter and none, with the stub at half, a quarter and none
too. At each of these, a try that finds no way runs again on an area about three times as wide before the next smaller clearance.

**A clearance too wide for the room beside an end is left for the next.** An end with a stub leaves only by a way that is free for at
least the clearance before the next grown box. An end with no such way ends the search at that clearance. So the gaps on both sides of
a leg in a narrow room are alike, and the whole route keeps the smaller clearance. With no clearance, no way is left out.

**The route is then centred.** Each inner leg whose two neighbours run the same way slides across to its place in its room, which
changes neither the length nor the bends:

- The middle leg of a Z and the steps of a staircase go to the middle of the room between the boxes.
- **A leg next to the leg along a box gone round turns late**: it goes to the far end of its room, in the way the route runs. That is
  the grown side of the next box or, for the leg before the last, the clearance before the end, whatever the stub is. So a route turns
  just before the box it goes round, and turns back just before the end it comes to.
- A leg keeps the middle when its far end enters a box or costs more in wires, and at no clearance.
- The leg along the box itself stays, because a slide would make the route longer.

`enters_any(&Obstacles, &[Point], exempt, &mut Work) -> bool` tells whether a leg goes into a box that does not let it through.
The engine keeps its first try of a connector by this test.

## The algorithm, and where it comes from

The algorithm is ours, written from the published one: Wybrow, Marriott and Stuckey, *Orthogonal Connector Routing*, Graph
Drawing 2009 (LNCS 5849).

- **The grid** is the Hanan grid of the routing area: lines along the grown obstacles' edges, through the ends and their stubs,
  and at the spacing beside each kept-apart wire. It is never built: its lines are two sorted lists, a vertex is a pair of
  indexes, and the search asks the obstacle buckets whether an edge is blocked.
- **The wires of an area** are gathered once, with those a spacing past it, and listed by the line each leg lies on: level legs
  by their `y`, upright ones by their `x`. An edge asks only the legs on the lines near it, found by bisection, so a route
  costs the same however many connectors lie elsewhere on the page.
- **The search** is A\* over (vertex, way of arrival). The heuristic is the Manhattan distance plus the bends the ends force
  (`forced_bends`, from a table of every sequence of at most six legs). It is a consistent lower bound, so the route found is the
  cheapest of the grid.
- **The buckets** are the uniform grid of the engine's snap index: a `BTreeMap` of cells and a list of big boxes. Each entry
  visited is charged. A cell is twice the median side of what it holds. For wires it is no more than their extent over the root
  of their number (32 a side at most). Where a window holds more entries than there are legs, each leg is looked at once.
- **Slanted legs** take no part in a search. They have buckets of their own (`Wires::slants_meeting`), by which a program finds the
  connectors a box lies on. A leg is in the buckets it passes, piece by piece, and in none that only its box covers. The legs the
  buckets name are then tested themselves.

No code was copied from `ortho-router` or `connector-routing`, and nothing of the LGPL routing library their surveys name was
read. `docs/provenance.md` has no row for this crate.

## Limits (every input is hostile)

| Limit | Value | Past it |
|---|---|---|
| Coordinates | within 1e6 of the origin, finite | A box or a leg is left out and counted; an end is refused |
| Obstacles in an area / wires in an area | 2,048 / 4,096 | `OutOfWork` |
| Lines on one axis | 8,192 | `OutOfWork` |
| States one route's searches expand | 200,000 | `OutOfWork` |
| Steps of one route (states, pushes, bucket entries, lines) | 2,000,000, and no more than the work it is given | `OutOfWork` |
| Bucket entries one edge query visits | 4,096 | The edge counts as blocked and the answer's `cut` says so |
| Wire legs one edge question looks at | 4,096 | The others add no cost to the edge and the answer's `cut` says so |
| Points of a route | 48 | `Refused` |

Every loop charges a `Work` before it runs. The same input gives the same route, bit for bit, on every machine: no hash map's
order is in any result, and there is no clock, no thread and no recursion.

## What it does not do

It does not nudge connectors already routed, route Steiner trees, curve a route or read a document. Straight and
centre-to-centre connectors are not searched.

## Tests

`integration-tests/crates/route/it/` holds the composed vectors (`vectors.rs`) and two oracles written apart from the search
(`oracle.rs`). `props.rs` holds the router's cost to the oracles on random scenes. The others are mirrored and turned scenes
(`symmetry.rs`), counted hostile inputs (`hostile.rs`), pages crowded with connectors (`crowd.rs`) and the slanted legs a box
lies on (`slants.rs`). `unit-tests/crates/route/` holds the cost of the listed wires to the sum over every leg of the page.
`fuzz/` is the `route_scene` target.
