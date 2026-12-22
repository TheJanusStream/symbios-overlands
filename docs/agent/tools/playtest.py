#!/usr/bin/env python3
"""playtest.py course NAME [--runs N] [--keys "W@3 ..."] | hunt NAME | route AREA... - play and report.

Plays the world's own course, hunt or game as a visitor does, through the agent's play verbs (#2014,
#2021):

    playtest.py course "Ridge run" --runs 3              # walk-to each gate in order, then the finish
    playtest.py course "Ridge run" --keys "W@6 W+D@0.4 W@3"   # or hold these keys from the start
    playtest.py hunt "Lost seeds"                         # start the hunt over and walk to every token
    playtest.py route plate_1 plate_2 plate_3 --reset Tower   # start a game over, walk its areas

A course: each run begins with `play start NAME` (the body set down just before the start, facing
through it), then drives the keys given or walks to each gate in order and then the finish, aiming
--past metres beyond each (a walk stops about a metre short of its point). The run's own events say
how it went: its time (`run_finished`), or why it ended without one (`run_abandoned`, a refused body,
a finish entered too early). It reports each run's time or reason, the best, and the gates a run
missed, from `play check`'s gates in order.

A hunt: `play reset NAME` forgets the agent's finds in it, then it walks to each token it has not
found, nearest first from where it stands, reading `play check` after each leg to see which are
found - a leg may pass and find another. It reports the tokens found, those it could not reach
(with how the walk ended), and the hunt's time from its first find to its last.

A route of areas (#2021): `play reset NAME` first when --reset names a game (or a hunt), then a walk to
each area in turn - to the centre of its volume nearest the body, from `play check`'s areas. Each leg
reports what the world's games did on the way, as the events say it: each rule fired (`Tower rule 2`,
`on a wrong step`), each timer started, stopped or run out; and then what the games hide, from
`status.play.hidden`. A leg whose walk ended short but inside its area (`play check`'s `inside`) is
reached, and says how the walk ended; so does one that was not.

Every pause between legs is on the clock, as for a person playing: the tool sends the next leg at
once. Exits 0 when every run finished (or the hunt completed, or every leg of a route was reached),
1 otherwise.
"""
import argparse
import math
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agentlib  # noqa: E402

PAST = 1.5  # metres a walk aims beyond each gate or token
PATIENCE = 20.0  # seconds to wait, after the last leg, for a run's ending to arrive
LEG_TIMEOUT = 300  # seconds a waited walk or drive may take before it is given up
SETTLE = 1.0  # seconds a route waits, after each walk, for the leg's events


def answer(*args, timeout=60):
    """One agent command's result, or exit with its error."""
    return agentlib.result(agentlib.agent(*args, timeout=timeout), " ".join(args[:2]))


def find(entries, key, name):
    """The entry of `play check`'s list named `name`, or exit naming the ones there are."""
    for entry in entries:
        if entry[key] == name:
            return entry
    names = ", ".join(repr(entry[key]) for entry in entries) or "none"
    raise SystemExit(f"no {key} {name!r} in this world; its {key}s: {names}")


def past(frm, to, metres):
    """`to` moved `metres` further along the line from `frm`, across the ground (x, z)."""
    dx, dz = to[0] - frm[0], to[1] - frm[1]
    gap = math.hypot(dx, dz)
    if gap < 1e-6:
        return to
    return (to[0] + dx / gap * metres, to[1] + dz / gap * metres)


def xz(point):
    return (point[0], point[2])


def course_route(entry, start_xz):
    """The points a walked run aims at, in order: each gate order's gate nearest the last point,
    then the finish nearest the last gate; each as (label, (x, z))."""
    route, at = [], start_xz
    orders = sorted({gate["order"] for gate in entry["gates"]})
    for order in orders:
        gates = [xz(gate["at"]) for gate in entry["gates"] if gate["order"] == order]
        gate = min(gates, key=lambda g: math.dist(g, at))
        route.append((f"gate {order}", gate))
        at = gate
    if entry["finishes"]:
        finish = min((xz(f) for f in entry["finishes"]), key=lambda f: math.dist(f, at))
        route.append(("the finish", finish))
    return route


def run_outcome(course, events):
    """What one run of `course` did, read from the events after its `play start`: a run's ending
    counts only after its own `run_started` (the run the start-over ended comes before it), and the
    first ending is the run's - a circuit's next lap starts in the step that finished the last."""
    out = {"started": False, "passed": 0, "gates": None, "seconds": None, "new_best": None,
           "abandoned": None, "refused": None, "too_early": None}
    for event in events:
        if event.get("course") != course:
            continue
        kind = event["kind"]
        if kind == "run_started":
            out.update(started=True, passed=0, gates=event["gates"])
        elif kind == "run_refused":
            out["refused"] = event["allowed"] + (" (a winged body counts as air)" if event.get("winged") else "")
        elif not out["started"]:
            continue
        elif kind == "gate_passed":
            out.update(passed=event["passed"], gates=event["gates"])
        elif kind == "finish_too_early":
            out["too_early"] = event["gates_left"]
        elif kind == "run_finished":
            out.update(seconds=event["seconds"], new_best=event.get("new_best"))
            return out
        elif kind == "run_abandoned":
            out["abandoned"] = event["reason"]
            return out
    return out


def ended(out):
    return out["seconds"] is not None or out["abandoned"] is not None


def follow(since, done, patience):
    """Events from `since` until `done(events)` holds or `patience` seconds pass: (events, next)."""
    seen, deadline = [], time.time() + patience
    while True:
        batch = answer("events", "--since", str(since), "--wait", "2")
        seen += batch["events"]
        since = batch["next"]
        if done(seen) or time.time() >= deadline:
            return seen, since


def leg(target, run):
    """One waited walk to (x, z): the `movement_ended` it printed."""
    args = ["walk-to", f"{target[0]:.2f}", f"{target[1]:.2f}", "--wait"] + (["--run"] if run else [])
    return answer(*args, timeout=LEG_TIMEOUT)


def describe(out, entry):
    """A run's line: its time, or why it has none, and the gates it missed."""
    if out["seconds"] is not None:
        return f"{out['seconds']:.3f} s" + (" (new best)" if out["new_best"] else "")
    if out["refused"] and not out["started"]:
        return f"refused: the start admits {out['refused']} only"
    if not out["started"]:
        return "no run started: the body never entered the start"
    orders = sorted({gate["order"] for gate in entry["gates"]})
    missed = orders[out["passed"]:]
    why = f"abandoned ({out['abandoned']})" if out["abandoned"] else "not finished"
    line = f"{why} - passed {out['passed']} of {len(orders)} gates"
    if missed:
        line += ", missed " + ", ".join(f"gate {order}" for order in missed)
    if out["too_early"] is not None:
        line += f"; the finish was entered with {out['too_early']} gates left"
    return line


def course(args):
    entry = find(answer("play", "check")["courses"], "course", args.name)
    if not entry["ready"]:
        print(f"{args.name}: not ready to run")
        for problem in entry["problems"]:
            print("  PROBLEM:", problem)
        return 1
    times, all_finished = [], True
    for run in range(1, args.runs + 1):
        started = answer("play", "start", args.name)
        since = started["events_seq"]
        note = ""
        if args.keys:
            drove = answer("drive", *args.keys.split(), "--wait", timeout=LEG_TIMEOUT)
            if drove.get("outcome") not in (None, "driven"):
                note = f"; the drive ended {drove.get('outcome')}"
        else:
            at = xz(started["position"])
            for label, point in course_route(entry, at):
                aim = past(at, point, args.past)
                walked = leg(aim, args.run)
                if walked.get("outcome") not in ("arrived", None):
                    note = f"; the walk to {label} ended {walked.get('outcome')} " \
                           f"{walked.get('distance_left_m', '?')} m short"
                    break
                at = point
        events, _ = follow(since, lambda seen: ended(run_outcome(args.name, seen)), args.patience)
        out = run_outcome(args.name, events)
        if out["seconds"] is not None:
            times.append(out["seconds"])
        else:
            all_finished = False
        print(f"run {run}: {describe(out, entry)}{note}")
    if times:
        print(f"best: {min(times):.3f} s ({len(times)} of {args.runs} runs finished)")
    else:
        print(f"best: none ({args.runs} runs, none finished)")
    return 0 if all_finished else 1


def nearest_first(points, frm):
    """`points` (index, (x, z)) in the order a walk from `frm` reaches them, nearest each time."""
    left, order, at = list(points), [], frm
    while left:
        nxt = min(left, key=lambda p: math.dist(p[1], at))
        left.remove(nxt)
        order.append(nxt)
        at = nxt[1]
    return order


def hunt(args):
    entry = find(answer("play", "check")["hunts"], "hunt", args.name)
    reset = answer("play", "reset", args.name)
    since = reset["events_seq"]
    status = answer("status")
    at = xz(status["position"])
    tokens = [(i, xz(token["at"])) for i, token in enumerate(entry["tokens"])]
    found, unreachable = set(), {}
    for index, point in nearest_first(tokens, at):
        if index in found:
            continue
        walked = leg(past(at, point, args.past), args.run)
        now = find(answer("play", "check")["hunts"], "hunt", args.name)["tokens"]
        found |= {i for i, token in enumerate(now) if token["found"]}
        if index not in found:
            unreachable[index] = (point, walked)
        at = xz(answer("status")["position"])
    events, _ = follow(since, lambda seen: any(e["kind"] == "hunt_completed" and e.get("hunt") == args.name
                                               for e in seen), 2 if unreachable else args.patience)
    done = [e for e in events if e["kind"] == "hunt_completed" and e.get("hunt") == args.name]
    print(f"{args.name}: found {len(found)} of {len(tokens)} tokens")
    for index, (point, walked) in sorted(unreachable.items()):
        print(f"  UNREACHABLE: token at ({point[0]:.2f}, {point[1]:.2f}) - the walk ended "
              f"{walked.get('outcome')} {walked.get('distance_left_m', '?')} m short")
    if done:
        best = " (new best)" if done[0].get("new_best") else ""
        print(f"time: {done[0]['seconds']:.3f} s{best}")
        return 0
    print("time: none - the hunt is not complete")
    return 1


def game_line(event):
    """A game's event as a leg reports it, or None for any other event."""
    kind = event["kind"]
    if kind == "rule_fired":
        return f"{event['game']} rule {event['rule']}" + (" on a wrong step" if event.get("wrong") else "")
    if kind == "timer_started":
        return f"timer {event['timer']} started: {event['seconds']} s"
    if kind == "timer_stopped":
        return f"timer {event['timer']} stopped"
    if kind == "timer_ran_out":
        return f"timer {event['timer']} ran out"
    return None


def route(args):
    areas = {entry["area"]: entry for entry in answer("play", "check").get("areas", [])}
    for name in args.areas:
        if name not in areas:
            names = ", ".join(repr(area) for area in sorted(areas)) or "none"
            raise SystemExit(f"no area {name!r} in this world; its areas: {names}")
        if not areas[name]["at"]:
            raise SystemExit(f"the area {name!r} is not placed one by one in the world, so it is never entered")
    since = answer("events", "--since", "0", "--wait", "0")["next"]
    if args.reset:
        reset = answer("play", "reset", args.reset)
        since = reset["events_seq"]
        print(f"{args.reset}: started over ({', '.join(reset.get('started_over', []))})")
    at = xz(answer("status")["position"])
    reached = 0
    for number, name in enumerate(args.areas, 1):
        point = min((xz(spot) for spot in areas[name]["at"]), key=lambda spot: math.dist(spot, at))
        walked = leg(point, args.run)
        # The walk has written its own ending, so an `events --wait` would
        # come back at once: sleep first, so a rule set off a few steps after
        # arrival (a chain through a start-over, a timer) lands in this leg.
        if args.settle > 0:
            time.sleep(args.settle)
        batch = answer("events", "--since", str(since), "--wait", "0")
        since = batch["next"]
        how = "reached"
        if walked.get("outcome") not in ("arrived", None):
            # Among the things standing in an area a walk can end stuck and still be in it (#2027):
            # the area is what the games go by, so it is what the leg goes by.
            inside = find(answer("play", "check")["areas"], "area", name).get("inside", False)
            how = ("reached, though the walk" if inside else "NOT REACHED: the walk") + \
                f" ended {walked.get('outcome')} {walked.get('distance_left_m', '?')} m short"
        reached += how.startswith("reached")
        print(f"leg {number}: {name} - {how}")
        for line in filter(None, map(game_line, batch["events"])):
            print(f"  {line}")
        status = answer("status")
        hidden = (status.get("play") or {}).get("hidden", [])
        listed = ", ".join(f"{h['piece']} ({h['game']})" for h in hidden) or "nothing"
        print(f"  hidden after: {listed}")
        at = xz(status["position"])
    print(f"reached {reached} of {len(args.areas)} areas")
    return 0 if reached == len(args.areas) else 1


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    sub = parser.add_subparsers(dest="what", required=True)
    c = sub.add_parser("course", help="run a course from its start")
    c.add_argument("name")
    c.add_argument("--runs", type=int, default=1)
    c.add_argument("--keys", help="drive these KEYS@SECONDS segments from the start instead of walking")
    h = sub.add_parser("hunt", help="start a hunt over and walk to every token")
    h.add_argument("name")
    for p in (c, h):
        p.add_argument("--past", type=float, default=PAST, help="metres to aim beyond each point")
        p.add_argument("--patience", type=float, default=PATIENCE,
                       help="seconds to wait for the ending after the last leg")
    r = sub.add_parser("route", help="walk to each area in turn and report what the games did")
    r.add_argument("areas", nargs="+", metavar="AREA")
    r.add_argument("--reset", metavar="NAME", help="start this game (or hunt) over first")
    r.add_argument("--settle", type=float, default=SETTLE,
                   help="seconds to wait for a leg's events after the walk ends")
    for p in (c, h, r):
        p.add_argument("--run", action="store_true", help="run each leg (hold Shift)")
    args = parser.parse_args(argv)
    return {"course": course, "hunt": hunt, "route": route}[args.what](args)


if __name__ == "__main__":
    sys.exit(main())
