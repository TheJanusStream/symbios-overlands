#!/usr/bin/env python3
"""Offline tests for the tools here: no agent, no daemon, no render tool.

    python3 -m unittest discover -s docs/agent/tools -p 'test_*.py'

thread.py's ground is stubbed with a plane, and what it writes is meshed as the engine meshes a spine
(a port of crates/records/src/mesher/sweeps.rs and bevy_math's Catmull-Rom), so a thread riding a lane is
judged against the lane's drawn top, not against the formula that laid it. rec.py talks to a stubbed
agent.
"""
import argparse
import contextlib
import io
import json
import math
import os
import sys
import tempfile
import time
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agentlib  # noqa: E402
import companion  # noqa: E402
import rec  # noqa: E402
import near  # noqa: E402
import playtest  # noqa: E402
import thread  # noqa: E402

# bevy_math's cardinal spline at tension 0.5 (CubicCardinalSpline::new_catmull_rom), mirrored ends
S = 0.5
CARDINAL = [[0.0, 1.0, 0.0, 0.0], [-S, 0.0, S, 0.0], [2 * S, S - 3, 3 - 2 * S, -S], [-S, 2 - S, S - 2, S]]


def add(a, b):
    return [x + y for x, y in zip(a, b)]


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def mul(a, k):
    return [x * k for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    n = math.sqrt(dot(a, a))
    return [x / n for x in a] if n > 1e-12 else [0.0, 0.0, 0.0]


def rotate_arc(frm, to, v):
    """glam's Quat::from_rotation_arc(frm, to) applied to v (Rodrigues)."""
    axis = cross(frm, to)
    s = math.sqrt(dot(axis, axis))
    if s < 1e-12:
        return v
    k, ang = mul(axis, 1 / s), math.atan2(s, dot(frm, to))
    return add(add(mul(v, math.cos(ang)), mul(cross(k, v), math.sin(ang))), mul(k, dot(k, v) * (1 - math.cos(ang))))


def stations(points, per):
    """spine_stations: (position, radius, normal, binormal) along the curve through (xyz, radius) points."""
    ctrl = [list(p) + [max(r, 0.005)] for p, r in points]
    ext = [sub(mul(ctrl[0], 2), ctrl[1])] + ctrl + [sub(mul(ctrl[-1], 2), ctrl[-2])]
    segs = [[[sum(ext[i + k][d] * CARDINAL[row][k] for k in range(4)) for d in range(4)] for row in range(4)]
            for i in range(len(ext) - 3)]
    per = max(2, min(64, per))
    raw = []
    for i in range((len(ctrl) - 1) * per + 1):
        t = i / per
        j = max(0, min(len(segs) - 1, int(math.floor(t))))
        a, b, c, d = segs[j]
        u = t - j
        pos = [a[k] + (b[k] + (c[k] + d[k] * u) * u) * u for k in range(4)]
        vel = [b[k] + (2 * c[k] + 3 * d[k] * u) * u for k in range(4)]
        raw.append((pos[:3], max(pos[3], 0.005), unit(vel[:3])))
    tangents = [t if t != [0.0, 0.0, 0.0] else [0.0, 1.0, 0.0] for _, _, t in raw]
    seed = [0.0, 1.0, 0.0] if abs(tangents[0][1]) < 0.9 else [1.0, 0.0, 0.0]
    normal = unit(cross(seed, tangents[0]))
    out = []
    for i, (pos, r, _) in enumerate(raw):
        if i:
            normal = rotate_arc(tangents[i - 1], tangents[i], normal)
        normal = unit(sub(normal, mul(tangents[i], dot(normal, tangents[i]))))
        out.append((pos, r, normal, unit(cross(tangents[i], normal))))
    return out


def drawn_triangles(gen, place):
    """The outer wall of every drawn spine of a thread.py generator, in world metres."""
    at = add([c / 1e4 for c in place["transform"]["translation"]],
             [c / 1e4 for c in gen.get("transform", {}).get("translation", [0, 0, 0])])
    tris = []
    for s in gen["children"]:
        scale = [c / 1e4 for c in s.get("transform", {}).get("scale", [10000] * 3)]
        points = [([c / 1e4 for c in p["position"]], p["radius"] / 1e4) for p in s["points"]]
        res = max(3, min(64, s["resolution"]))
        rings = [[add(pos, mul(add(mul(n, math.cos(math.tau * j / res)), mul(b, math.sin(math.tau * j / res))), r))
                  for j in range(res + 1)] for pos, r, n, b in stations(points, s["samples_per_segment"])]
        world = [[[at[k] + v[k] * scale[k] for k in range(3)] for v in ring] for ring in rings]
        for r0, r1 in zip(world, world[1:]):
            for j in range(res):
                tris.append((r0[j], r1[j], r1[j + 1]))
                tris.append((r0[j], r1[j + 1], r0[j + 1]))
    return tris


def top_at(tris, x, z):
    """The highest crossing of the vertical line through (x, z) with the triangles, or None."""
    best = None
    for a, b, c in tris:
        if not (min(a[0], b[0], c[0]) <= x <= max(a[0], b[0], c[0])
                and min(a[2], b[2], c[2]) <= z <= max(a[2], b[2], c[2])):
            continue
        det = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2])
        if abs(det) < 1e-14:
            continue
        l1 = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / det
        l2 = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / det
        if min(l1, l2, 1 - l1 - l2) < -1e-9:
            continue
        y = l1 * a[1] + l2 * b[1] + (1 - l1 - l2) * c[1]
        best = y if best is None else max(best, y)
    return best


def lay(out, name, spec, options, ground):
    """Run thread.py on a stubbed ground; returns the drawn triangles of what it wrote."""
    argv = ["thread.py", "did:plc:test", "record.json", name, out, spec] + options
    with mock.patch.object(thread, "ground", lambda did, record, xz: ([ground(x, z) for x, z in xz], [0.0] * len(xz))), \
            mock.patch.object(sys, "argv", argv), contextlib.redirect_stdout(io.StringIO()):
        thread.main()
    with open(os.path.join(out, f"{name}.gen.json")) as g, open(os.path.join(out, f"{name}.place.json")) as p:
        return drawn_triangles(json.load(g), json.load(p))


LANE = ["--radius", "4.0", "--flat", "0.08", "--lift", "0.055", "--resolution", "28"]
RUT_LIFT = 0.008


def rut(off):
    return ["--radius", "0.21", "--flat", "0.06", "--lift", str(RUT_LIFT), "--ride", f"4.0,0.08,0.055,{off}",
            "--resolution", "12", "--taper-start", "--taper-end"]


class Ride(unittest.TestCase):
    """thread.py --ride: a thread laid on a flat lane's drawn top, --lift over it."""

    def clearance(self, ground, z, off):
        with tempfile.TemporaryDirectory() as out:
            lane = lay(out, "lane", "-20,0 20,0", LANE, ground)
            thread_ = lay(out, "rut", f"-20,{z} 20,{z}", rut(off), ground)
        return [top_at(thread_, x, z) - top_at(lane, x, z) for x in (-6.0, -3.0, 0.0, 3.0, 6.0)]

    def test_a_rut_on_a_side_slope_reads_the_ground_under_the_lanes_middle(self):
        # a 3% grade along the lane and a 5% slope across it (rising to the south, +Z): the lane rests on the
        # ground under its middle, so a rut read from the ground under itself was 3.6 cm off, the downhill
        # one buried and the uphill one proud
        def ground(x, z):
            return 0.03 * x + 0.05 * z
        for z, off in ((0.725, 0.725), (-0.725, -0.725)):   # heading east, the middle is north: left of the
            for gap in self.clearance(ground, z, off):          # south rut, right of the north one
                self.assertAlmostEqual(gap, RUT_LIFT, delta=0.004, msg=f"rut at z {z}")

    def test_a_verge_on_a_grade_takes_the_lens_fall_of_the_graded_section(self):
        # on a 10% grade the lane's section is sqrt(F^2 + g^2) / F = 2.0 times as tall as on level ground, so
        # its top 3 m out falls twice as far: the level ground's fall left the thread 6.5 cm proud
        for gap in self.clearance(lambda x, z: 0.10 * x, 3.0, 3.0):
            self.assertAlmostEqual(gap, RUT_LIFT, delta=0.004)

    def test_a_ride_past_the_lanes_edge_is_refused(self):
        # OFF 4 on a 4 m lane was clamped to the lane's whole fall: the thread sat at the lane's centreline
        # height, under the ground, without a word
        with tempfile.TemporaryDirectory() as out, self.assertRaises(SystemExit) as refused:
            lay(out, "rut", "-20,4 20,4", rut(4.0), lambda x, z: 0.0)
        self.assertIn("past the lane's edge", str(refused.exception.code))


class Apply(unittest.TestCase):
    """rec.py apply's closing CHECK line."""

    def test_a_pointer_may_name_an_item_with_a_space(self):
        # a game is named as people read it, "The Waking" (#2025): the line was split at its first
        # space, sending the pointer "/generators/The" and a value file "Waking gen/..."
        sent = []
        answer = {"ok": True, "result": {"changed": True, "adjusted_at": [], "z_fighting": [],
                                         "ignored_at": [],
                                         "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}}

        def agent(*args):
            sent.append(args)
            return answer
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "gen"))
            with open(os.path.join(d, "gen", "the_waking.json"), "w") as fh:
                json.dump({"$type": "network.symbios.gen.rules", "rules": []}, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("/generators/The Waking gen/the_waking.json  # the game\n")
            self.assertEqual([(p, os.path.relpath(f, d)) for p, f, _ in rec.edits(edits)],
                             [("/generators/The Waking", os.path.join("gen", "the_waking.json"))])
            with mock.patch.object(rec.agentlib, "agent", agent), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(io.StringIO()):
                rec.main()
        self.assertEqual([a[1:3] for a in sent if len(a) > 2 and a[1] == "set"],
                         [("set", "/generators/The Waking")])

    def test_a_dropped_key_is_not_called_an_ignored_edit(self):
        # the daemon writes the edit, then names the keys the record has no field for: the edit is live
        answer = {"ok": True, "result": {"changed": True, "adjusted_at": [], "z_fighting": [],
                                         "ignored_at": ["/generators/yew/material/texture/color_base"],
                                         "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}}
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "yew.json"), "w") as fh:
                json.dump({}, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("/generators/yew yew.json\n")
            out = io.StringIO()
            with mock.patch.object(rec.agentlib, "agent", lambda *args: answer), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as stopped:
                rec.main()
        self.assertEqual(stopped.exception.code, 3)
        check = [line for line in out.getvalue().splitlines() if line.startswith("CHECK:")]
        self.assertEqual(check, ["CHECK: 1 edit(s) ignored a key - read the lines above, then save (or fix) on "
                                 "purpose"])


    def test_a_grammar_left_unchecked_for_z_fighting_stops_the_chain(self):
        # past 3 s the daemon's check names what it did not finish (#1503): z_fighting=0 there is
        # not an all-clear, so the apply must not read as clean
        answer = {"ok": True, "result": {"changed": True, "adjusted_at": [], "z_fighting": [],
                                         "z_fighting_unchecked": ["/generators/town"], "ignored_at": [],
                                         "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}}
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "town.json"), "w") as fh:
                json.dump({}, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("/generators/town town.json\n")
            out = io.StringIO()
            with mock.patch.object(rec.agentlib, "agent", lambda *args: answer), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as stopped:
                rec.main()
        self.assertEqual(stopped.exception.code, 3)
        text = out.getvalue()
        self.assertIn("z-fighting not checked in time for: /generators/town", text)
        self.assertIn("CHECK: 1 edit(s) left z-fighting unchecked", text)

    def test_a_grammar_that_draws_nothing_stops_the_chain(self):
        # a grammar with a line that does not parse draws nothing, and z_fighting=0 then means nothing
        # was there to fight (#1507): the daemon names it with the editor's message
        answer = {"ok": True, "result": {"changed": True, "adjusted_at": [], "z_fighting": [],
                                         "ignored_at": [],
                                         "grammars": [{"node": "/generators/barn", "error": "line 6: bad"},
                                                      {"node": "/generators/barn/children/2", "terminals": 40}],
                                         "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}}
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "barn.json"), "w") as fh:
                json.dump({}, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("/generators/barn barn.json\n")
            out = io.StringIO()
            with mock.patch.object(rec.agentlib, "agent", lambda *args: answer), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as stopped:
                rec.main()
        self.assertEqual(stopped.exception.code, 3)
        text = out.getvalue()
        self.assertIn("WARNING: the grammar at /generators/barn draws nothing: line 6: bad", text)
        self.assertNotIn("/generators/barn/children/2", text)
        self.assertIn("CHECK: 1 edit(s) drew nothing with a grammar", text)

    def test_edits_past_the_live_ceiling_say_they_reached_nobody(self):
        # Ashmere, sessions 883-885 (#1500): every live edit was refused at the wire while apply read as
        # clean, so the owner was told of changes nobody could see. A NOTE says so; saving is what
        # shows them (#1499), so it is not a reason to stop an `apply && save` chain
        answer = {"ok": True, "result": {"changed": True, "adjusted_at": [], "z_fighting": [],
                                         "ignored_at": [],
                                         "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2},
                                         "live_sync": {"bytes": 1500000, "ceiling_bytes": 921600,
                                                       "refused": "past the ceiling"}}}
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "fog.json"), "w") as fh:
                json.dump(1234500, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("/environment/fog_visibility fog.json\n")
            out = io.StringIO()
            with mock.patch.object(rec.agentlib, "agent", lambda *args: answer), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(out):
                rec.main()
        text = out.getvalue()
        self.assertIn("NOTE: the world is past the live ceiling (1500000 of 921600 bytes)", text)
        self.assertNotIn("CHECK:", text)

    def run_apply(self, answers, lines):
        """rec.py apply over an EDITS file of `lines` (each value `{}`), the stubbed agent answering
        each set with the next of `answers`: (stdout, exit code)."""
        replies = iter(answers)
        with tempfile.TemporaryDirectory() as d:
            for line in lines:
                with open(os.path.join(d, line.split()[1]), "w") as fh:
                    json.dump({}, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("".join(f"{line}\n" for line in lines))
            out = io.StringIO()
            code = 0
            with mock.patch.object(rec.agentlib, "agent", lambda *args: next(replies)), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(out):
                try:
                    rec.main()
                except SystemExit as stopped:
                    code = stopped.code
        return out.getvalue(), code

    def test_a_placement_naming_a_missing_generator_stops_the_chain(self):
        # live session 20 (#1857): 66 placements named ct_padfar_* generators never written, every set
        # read as clean and the save kept pads that draw nothing. The record the apply leaves is the
        # last answer's: a WARNING per generator with its placements, and a CHECK
        clean = {"changed": True, "adjusted_at": [], "z_fighting": [], "ignored_at": [],
                 "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}
        missing = dict(clean, missing_generators=[
            {"generator": "ct_padfar_pink", "count": 18,
             "placements": [f"/placements/{i}" for i in range(40, 56)]}])
        text, code = self.run_apply([{"ok": True, "result": missing}], ["/placements/40 pad.json"])
        self.assertEqual(code, 3)
        self.assertIn("missing_generators=1", text)
        self.assertIn("WARNING: the record holds no generator ct_padfar_pink: 18 placement(s) name it and "
                      "draw nothing (/placements/40, /placements/41, ", text)
        self.assertIn("/placements/55 and 2 more)", text)
        self.assertIn("CHECK: 1 edit(s) left placements naming generators the record does not hold", text)

    def test_a_placement_set_before_its_generator_is_not_a_check(self):
        # an EDITS file may place a thing before its generator's line: the record named it missing until
        # then, but the apply left none, so the chain goes on
        clean = {"changed": True, "adjusted_at": [], "z_fighting": [], "ignored_at": [],
                 "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}
        missing = dict(clean, missing_generators=[
            {"generator": "pad", "count": 1, "placements": ["/placements/40"]}])
        text, code = self.run_apply([{"ok": True, "result": missing}, {"ok": True, "result": clean}],
                                    ["/placements/40 pad_place.json", "/generators/pad pad.json"])
        self.assertEqual(code, 0, text)
        self.assertIn("missing_generators=1", text)
        self.assertNotIn("WARNING", text)
        self.assertNotIn("CHECK:", text)

    def test_a_world_already_dangling_applies_with_a_warning(self):
        # a placement an older session or a person's editor left naming a generator the record does not
        # hold is in every answer, the last included: it is warned of, but it is not this apply's, so it
        # does not stop every `apply && save` on that world (the review of #1857)
        clean = {"changed": True, "adjusted_at": [], "z_fighting": [], "ignored_at": [],
                 "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}
        old = dict(clean, missing_generators=[
            {"generator": "pad", "count": 2, "placements": ["/placements/3", "/placements/9"]}],
            missing_generators_before={"pad": 2})
        text, code = self.run_apply([{"ok": True, "result": old}, {"ok": True, "result": old}],
                                    ["/environment/fog_visibility fog.json", "/generators/barn barn.json"])
        self.assertEqual(code, 0, text)
        self.assertIn("WARNING: the record holds no generator pad: 2 placement(s) name it and draw "
                      "nothing (/placements/3, /placements/9) - the record held them before this apply",
                      text)
        self.assertNotIn("CHECK:", text)

    def test_an_apply_adding_a_dangling_placement_to_such_a_world_still_stops(self):
        # the same world, and an edit that places one more thing naming a missing generator - an old
        # one, or a new one - stops the chain as on a clean world
        clean = {"changed": True, "adjusted_at": [], "z_fighting": [], "ignored_at": [],
                 "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}
        old = {"generator": "pad", "count": 2, "placements": ["/placements/3", "/placements/9"]}
        first = dict(clean, missing_generators=[old], missing_generators_before={"pad": 2})
        for added in ([dict(old, count=3, placements=old["placements"] + ["/placements/40"])],
                      [old, {"generator": "ct_padfar_pink", "count": 1, "placements": ["/placements/40"]}]):
            last = dict(clean, missing_generators=added, missing_generators_before={"pad": 2})
            text, code = self.run_apply([{"ok": True, "result": first}, {"ok": True, "result": last}],
                                        ["/environment/fog_visibility fog.json", "/placements/- pad.json"])
            self.assertEqual(code, 3, text)
            self.assertIn("CHECK: 1 edit(s) left placements naming generators the record does not hold",
                          text)

    def test_a_refused_copy_stops_the_apply_with_the_daemons_words(self):
        # #1870: a copy written [x, z] read as no copy and was not drawn, unsaid; the daemon now refuses
        # the set naming the copy, and apply stops there with its words (a set refused writes nothing)
        why = ("the copy at /placements/26/copies/1 ([1200,3400]) has fewer than three numbers, so it "
               "would not be drawn as written: ... an unturned copy is [x, z, 0]")
        text, code = self.run_apply([{"ok": False, "error": why}], ["/placements/26 yard.json"])
        self.assertEqual(code, f"set /placements/26 failed: {why}")
        self.assertNotIn("ok /placements/26", text)

    def test_the_usage_names_every_reason_apply_stops(self):
        # the usage text is what rec.py prints for a bad call: it listed three reasons to exit 3 after
        # the check's time limit (#1503) made a fourth (session 885's review); #1857 made a sixth
        answer = {"ok": True, "result": {"changed": True, "adjusted_at": ["/generators/a/x"],
                                         "z_fighting": [{"a": "/generators/a", "b": "/generators/b"}],
                                         "z_fighting_unchecked": ["/generators/a"],
                                         "ignored_at": ["/generators/a/y"],
                                         "grammars": [{"node": "/generators/a", "error": "line 1: bad"}],
                                         "missing_generators": [{"generator": "b", "count": 1,
                                                                 "placements": ["/placements/0"]}],
                                         "record_size": {"largest": "room", "bytes": 1, "budget_bytes": 2}}}
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "a.json"), "w") as fh:
                json.dump({}, fh)
            edits = os.path.join(d, "EDITS")
            with open(edits, "w") as fh:
                fh.write("/generators/a a.json\n")
            out = io.StringIO()
            with mock.patch.object(rec.agentlib, "agent", lambda *args: answer), \
                    mock.patch.object(sys, "argv", ["rec.py", "apply", "room", edits]), \
                    contextlib.redirect_stdout(out), self.assertRaises(SystemExit):
                rec.main()
        [check] = [line for line in out.getvalue().splitlines() if line.startswith("CHECK:")]
        labels = [part.split(" edit(s) ", 1)[1] for part in check[len("CHECK: "):].split(" - ")[0].split(", ")]
        self.assertEqual(len(labels), 6, check)
        usage = " ".join(rec.__doc__.split())
        for label in labels:
            self.assertIn(label, usage)


class RenderFlags(unittest.TestCase):
    """views.py and compare.py draw an hour and a weather (#1730)."""

    def test_the_hour_and_weather_are_taken_out_wherever_they_stand(self):
        rest, flags = agentlib.split_render_flags(
            ["--hour", "18", "did:plc:x", "room.json", "out.png", "--weather=rain:0.6", "a 1 2 3 90"])
        self.assertEqual(rest, ["did:plc:x", "room.json", "out.png", "a 1 2 3 90"])
        self.assertEqual(flags, ["--hour=18", "--weather=rain:0.6"])

    def test_a_negative_hour_is_passed_on_as_a_value(self):
        # As `--hour -3` the render tool's parser reads -3 as a flag of its own.
        _, flags = agentlib.split_render_flags(["--hour", "-3", "did:plc:x"])
        self.assertEqual(flags, ["--hour=-3"])

    def test_a_flag_without_its_value_is_refused(self):
        for argv in (["did:plc:x", "room.json", "out.png", "--hour"], ["--hour=", "did:plc:x"],
                     ["--hour", "--weather", "rain:0.5", "did:plc:x"]):
            with self.assertRaises(SystemExit, msg=argv):
                agentlib.split_render_flags(argv)

    def test_every_view_is_drawn_at_the_hour_and_in_the_weather(self):
        from PIL import Image
        import views
        calls = []

        def fake_render(*args, timeout=180):
            calls.append(args)
            Image.new("RGB", (64, 32)).save(args[args.index("--out") + 1])
            return "", ""

        with tempfile.TemporaryDirectory() as tmp:
            argv = ["views.py", "--hour", "6", "did:plc:x", os.path.join(tmp, "room.json"),
                    os.path.join(tmp, "out.png"), "a 0 2 0 90", "--weather", "fog:0.4", "b 1 2 1 180"]
            with mock.patch.object(agentlib, "render", fake_render), mock.patch.object(sys, "argv", argv), \
                    contextlib.redirect_stdout(io.StringIO()):
                views.main()
        self.assertEqual(len(calls), 2)
        for args in calls:
            self.assertIn("--hour=6", args)
            self.assertIn("--weather=fog:0.4", args)

    def test_a_view_that_did_not_render_says_what_the_render_tool_said(self):
        import views

        def failing_render(*args, timeout=180):
            return "", "error: invalid value 'rian:0.5' for '--weather <WEATHER>'"

        with tempfile.TemporaryDirectory() as tmp:
            argv = ["views.py", "--weather", "rian:0.5", "did:plc:x", os.path.join(tmp, "room.json"),
                    os.path.join(tmp, "out.png"), "a 0 2 0 90"]
            with mock.patch.object(agentlib, "render", failing_render), mock.patch.object(sys, "argv", argv), \
                    self.assertRaises(SystemExit) as stop:
                views.main()
        self.assertIn("invalid value 'rian:0.5'", str(stop.exception.code))


def point(x, z, ground_m, under=None):
    """One point of a terrain report, as `render --terrain-report --at` writes it."""
    p = {"x": x, "z": z, "ground_m": ground_m, "slope_deg": 4.0, "downhill": [1.0, 0.0],
         "contour_yaw_deg": 90.0, "biome": "grass"}
    if under is not None:
        p["under_water_m"] = under
    return p


def reporting(water, points):
    """A stand-in for `agentlib.render` that answers every call with one terrain report."""
    report = {"points": points}
    if water is not None:
        report["water"] = water
    else:
        report["water"] = None   # a dry world: the report's `water` is null
    return lambda *args, **kwargs: ("a line the tool logs first\n" + json.dumps(report), "")


LAKE_ONLY = {"bodies": [{"cells": 285, "level_m": 38.0}], "flooded_share": 0.0, "level_m": None}


class Water(unittest.TestCase):
    """The ground tools on a world without a sea (#2009): live session 32's world has one lake at 38 m,
    its report says `water.level_m: null`, and ground.py died on `None - float`. thread.py, hedge.py
    and fence.py read the same field. A dry world reports no `water` at all."""

    def said(self, water, points, *options):
        import ground
        argv = ["ground.py", "did:plc:test", "record.json", *[f"{p['x']},{p['z']}" for p in points], *options]
        out = io.StringIO()
        with mock.patch.object(agentlib, "render", reporting(water, points)), \
                mock.patch.object(sys, "argv", argv), contextlib.redirect_stdout(out):
            ground.main()
        return out.getvalue().splitlines()

    def test_a_world_whose_only_water_is_a_lake_is_read(self):
        lines = self.said(LAKE_ONLY, [point(3.0, 4.0, 40.25), point(-12.0, 7.0, 37.5, under=0.5)])
        self.assertEqual(lines[0], "no sea, 1 lake at 38.0 m (285 cells), floods 0%")
        self.assertIn("ground 40.25 dry slope", lines[1])
        self.assertIn("ground 37.50 UNDER 0.50 slope", lines[2])

    def test_a_dry_world_is_read(self):
        lines = self.said(None, [point(0.0, 0.0, 12.0)])
        self.assertEqual(lines[0], "no water")
        self.assertIn("ground 12.00 dry slope", lines[1])

    def test_a_sea_is_read_against_its_level(self):
        sea = {"level_m": 12.0, "flooded_share": 0.23}
        lines = self.said(sea, [point(1.0, 1.0, 10.0, under=2.0), point(2.0, 2.0, 15.5), point(3.0, 3.0, 12.0)])
        self.assertEqual(lines[0], "water level 12.0 m, floods 23%")
        self.assertIn("ground 10.00 UNDER 2.00 slope", lines[1])
        self.assertIn("ground 15.50 above 3.50 slope", lines[2])
        self.assertIn("ground 12.00 above 0.00 slope", lines[3])
        # the depth is said once, as UNDER, not again in the trailing JSON of what is left over
        self.assertNotIn("under_water_m", lines[1])

    def test_a_point_under_a_lake_above_the_sea_is_under_it(self):
        # read against the sea alone, as before #2009, this point stood 25.5 m over the water
        both = {"level_m": 12.0, "flooded_share": 0.31,
                "bodies": [{"cells": 285, "level_m": 38.0}, {"cells": 40, "level_m": 51.5}]}
        lines = self.said(both, [point(5.0, 5.0, 37.5, under=0.5)])
        self.assertEqual(lines[0], "water level 12.0 m, 2 lakes at 38.0 m (285 cells), 51.5 m (40 cells), floods 31%")
        self.assertIn("ground 37.50 UNDER 0.50 slope", lines[1])

    def test_the_lay_and_what_is_left_over_are_still_printed(self):
        p = point(3.0, 4.0, 40.25)
        p["footprint"] = {"radius_m": 2.0, "rests_on_m": 40.1, "lowest_m": 39.8, "drop_m": 0.3}
        lines = self.said(LAKE_ONLY, [p], "--lay", "0")
        self.assertIn('{"footprint": {"radius_m": 2.0', lines[1])
        self.assertIn(" lay [", lines[1])

    def test_the_shared_ground_reads_depths_a_point_at_a_time(self):
        points = [point(0.0, 0.0, 40.0), point(1.0, 0.0, 37.5, under=0.5), point(2.0, 0.0, 36.0, under=2.0)]
        for water in (LAKE_ONLY, None, {"level_m": 39.0, "flooded_share": 0.5}):
            with mock.patch.object(agentlib, "render", reporting(water, points)):
                heights, under = thread.ground("did:plc:test", "record.json", [(0, 0), (1, 0), (2, 0)])
            self.assertEqual(heights, [40.0, 37.5, 36.0])
            self.assertEqual(under, [0.0, 0.5, 2.0])

    def test_the_warning_names_the_wet_samples_and_the_deepest(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            thread.warn_wet([(0.04, 0.0), (1.0, 0.0), (2.0, 0.0)], [0.0, 0.5, 2.0, 9.0])   # the last: the origin's
            thread.warn_wet([(0.0, 0.0)], [0.0])
        self.assertEqual(out.getvalue(),
                         "warning: 2 samples are under the water (the deepest by 2.00 m), e.g. [(1.0, 0.0), (2.0, 0.0)]\n")

    def test_a_hedge_and_a_fence_are_laid_on_a_world_without_a_sea(self):
        import fence
        import hedge
        def lake_ground(did, record, xz):
            # a lake over the run's east end: what `thread.ground` answers on live session 32's world
            return [38.0 + 0.01 * x for x, z in xz], [0.4 if x > 10.0 else 0.0 for x, z in xz]
        with tempfile.TemporaryDirectory() as tmp:
            out = io.StringIO()
            argv = ["hedge.py", "did:plc:test", "record.json", "hedge", tmp, "0,0 20,0"]
            with mock.patch.object(hedge, "ground", lake_ground), mock.patch.object(sys, "argv", argv), \
                    contextlib.redirect_stdout(out):
                hedge.main()
            self.assertIn("samples are under the water (the deepest by 0.40 m)", out.getvalue())
            self.assertTrue(os.path.exists(os.path.join(tmp, "hedge.gen.json")))
            argv = ["fence.py", "did:plc:test", "record.json", "fence", tmp, "0,0 20,0"]
            with mock.patch.object(fence, "ground", lake_ground), mock.patch.object(sys, "argv", argv), \
                    contextlib.redirect_stdout(io.StringIO()):
                fence.main()
            self.assertTrue(os.path.exists(os.path.join(tmp, "fence.gen.json")))


class Near(unittest.TestCase):
    """near.py's footprint reading (--box), session 885."""

    RECORD = {"placements": [
        {"$type": "network.symbios.place.absolute", "generator_ref": "post",
         "transform": {"translation": [100000, 0, 30000]}},
        {"$type": "network.symbios.place.scatter", "generator_ref": "apple",
         "bounds": {"type": "circle", "center": [120000, 0], "radius": 70000}},
    ]}

    def distance(self, name, box, within=20.0):
        return {s.split(" #")[0]: (d, s) for d, s in near.near(self.RECORD, 0.0, 0.0, within, box)}.get(name)

    def test_a_box_measures_from_its_edge_turned_as_place_yaw_counts(self):
        # 16 x 4 m round (0, 0), the post at (10, 3): past its east end by 2 m and off its axis by 1 m
        self.assertAlmostEqual(self.distance("post", (16.0, 4.0, 0.0))[0], math.hypot(2.0, 1.0))
        # place --yaw 90 turns the long side north-south: the post is 10 - 4/2 = 8 m off its side
        self.assertAlmostEqual(self.distance("post", (16.0, 4.0, 90.0))[0], 8.0)
        # clockwise seen from above turns the box's east end toward +Z (south), toward the post 16.7
        # degrees south of east: at 30 it lies near the axis, 2.2 m past the end; at -30 it is 5.6 m
        # off the side - which way the box turns decides it
        self.assertLess(self.distance("post", (16.0, 4.0, 30.0))[0], 2.5)
        self.assertGreater(self.distance("post", (16.0, 4.0, -30.0))[0], 5.0)

    def test_a_scatter_reaching_into_a_box_says_how_far(self):
        d, text = self.distance("apple", (16.0, 4.0, 0.0))
        self.assertAlmostEqual(d, 4.0)
        self.assertIn("reaches 3.0 m in", text)
        # measured from the box's centre alone the garth is 12 m off: the point reading's blind spot
        self.assertNotIn("reaches", self.distance("apple", None)[1])

    def test_a_scatter_is_listed_by_its_reach_from_a_box_but_its_centre_from_a_point(self):
        # the apple garth's edge is 4 - 7 < 0 m from the box, so a 1 m search lists it; a point search
        # from (0, 0) keeps the old rule, its centre 12 m away, outside 8 m
        self.assertIsNotNone(self.distance("apple", (16.0, 4.0, 0.0), within=1.0))
        self.assertIsNone(self.distance("apple", None, within=8.0))

    def test_a_thing_inside_a_box_is_0_m_off(self):
        # a 24 x 8 box round (0, 0) holds the post at (10, 3): 0 m, not the 1 m to its nearest side -
        # the horse set inside a cottage (session 879) is what the reading is for
        self.assertEqual(self.distance("post", (24.0, 8.0, 0.0))[0], 0.0)

    def test_only_a_reach_that_comes_in_is_named_and_the_edge_decides_the_listing(self):
        # the post 2.2 m off the 16 x 4 box reaches nothing in, so it says nothing
        self.assertNotIn("reaches", self.distance("post", (16.0, 4.0, 0.0))[1])
        # a 2 x 2 box: the garth's centre is 11 m off its edge, so its 7 m circle stops 4 m short
        box = (2.0, 2.0, 0.0)
        self.assertNotIn("reaches", self.distance("apple", box)[1])
        self.assertIsNotNone(self.distance("apple", box, within=4.5))
        self.assertIsNone(self.distance("apple", box, within=3.5))
        # without a box nothing reaches in: the note is the footprint reading's
        self.assertNotIn("reaches", near.near(self.RECORD, 12.0, 0.0, 8.0, None)[0][1])


class NearRect(unittest.TestCase):
    """near.py --box reads a rect scatter as the rectangle it is, turned by its `rotation` as the
    world's sampler turns it (session 885's review: read as the circle through its corners, a field 5 m
    clear 'reached 21.3 m in')."""

    # a 60 x 8 m field (half sizes 30 x 4) whose south edge is at z = -8
    FIELD = {"$type": "network.symbios.place.scatter", "generator_ref": "wheat",
             "bounds": {"type": "rect", "center": [0, -120000], "extents": [300000, 40000], "rotation": 0}}

    def record(self, rotation=0, center=None, extents=None):
        field = json.loads(json.dumps(self.FIELD))
        field["bounds"]["rotation"] = rotation
        if center:
            field["bounds"]["center"] = center
        if extents:
            field["bounds"]["extents"] = extents
        return {"placements": [field]}

    def test_a_field_clear_of_a_box_is_listed_by_its_gap(self):
        # the 10 x 6 box round (0, 0) ends at z = -3: the field is 5 m clear
        box = (10.0, 6.0, 0.0)
        self.assertEqual(near.near(self.record(), 0.0, 0.0, 4.9, box), [])
        [(_, text)] = near.near(self.record(), 0.0, 0.0, 5.1, box)
        self.assertNotIn("reaches", text)

    def test_a_field_turned_through_a_box_says_how_far_in(self):
        # a quarter turn (pi/2 on the wire) runs it north-south through the box: x in [-4, 4] against
        # the box's [-5, 5], so the least move that parts them is 4 + 5 = 9 m
        [(_, text)] = near.near(self.record(15708), 0.0, 0.0, 0.0, (10.0, 6.0, 0.0))
        self.assertIn("reaches 9.0 m in", text)

    def test_a_strip_beside_the_boxs_end_is_its_true_gap(self):
        # a 1 x 40 m strip at (8, -8) spans x 7.5 to 8.5; the box's east end is at x = 5: 2.5 m clear,
        # though its corners' circle would reach 20 m in
        strip = self.record(center=[80000, -80000], extents=[5000, 200000])
        self.assertEqual(near.near(strip, 0.0, 0.0, 2.4, (10.0, 6.0, 0.0)), [])
        self.assertEqual(len(near.near(strip, 0.0, 0.0, 2.6, (10.0, 6.0, 0.0))), 1)

    def test_a_turned_field_is_turned_as_the_world_scatters_it(self):
        # the box turned 30 degrees clockwise, the field turned the same 30 (0.5236 rad) with its
        # centre 12 m along the box's own +Z: side by side, 12 - 4 - 3 = 5 m clear
        t = math.radians(30)
        center = [round(-12 * math.sin(t) * 1e4), round(12 * math.cos(t) * 1e4)]
        box = (10.0, 6.0, 30.0)
        self.assertEqual(near.near(self.record(5236, center), 0.0, 0.0, 4.9, box), [])
        self.assertEqual(len(near.near(self.record(5236, center), 0.0, 0.0, 5.1, box)), 1)
        # turned the other way its long side swings into the box: the sign of the turn decides it
        [(_, text)] = near.near(self.record(-5236, center), 0.0, 0.0, 0.0, box)
        self.assertIn("reaches", text)


class Clock:
    """companion.py's time, moved by hand."""

    def __init__(self):
        self.now = 1000.0

    def time(self):
        return self.now

    def strftime(self, _fmt):
        return "00:00:00"

    def sleep(self, seconds):
        self.now += seconds


class CompanionTool(unittest.TestCase):
    """companion.py against a stubbed agent: its blocked follow, its body changes and its run.

    A follow steers straight at the admin: in the Cat Tree Forest (live session 20) Catoid pressed
    against a fallen oak across that line, then against a trunk the owner had climbed.
    """

    CAT = dict(persona="cat", side="left", avoid=[], idle=8.0, fleet=False, water_level=None, pause_file=None)
    FACTORY = dict(CAT, persona="factory", side="right", fleet=True)

    def setUp(self):
        self.clock, self.calls, self.status, self.refuse = Clock(), [], None, {}
        for patch in (mock.patch.object(companion, "time", self.clock),
                      mock.patch.object(companion, "agent", self.agent),
                      mock.patch.object(companion, "PAUSE", None)):
            patch.start()
            self.addCleanup(patch.stop)
        random_state = companion.random.getstate()
        companion.random.seed(7)
        self.addCleanup(companion.random.setstate, random_state)
        self.out = io.StringIO()
        quiet = contextlib.redirect_stdout(self.out)
        quiet.__enter__()
        self.addCleanup(quiet.__exit__, None, None, None)

    def agent(self, *args, timeout=None):
        """`status` answers self.status (not running while it is None), a command named in
        self.refuse is refused in its words, and anything else is done."""
        self.calls.append(args)
        if args[0] == "status":
            if self.status is None:
                return {"ok": False, "error": "the agent is not running"}
            return {"ok": True, "result": self.status}
        if args[0] in self.refuse:
            return {"ok": False, "error": self.refuse[args[0]]}
        return {"ok": True, "result": {}}

    def make(self, **opts):
        return companion.Companion(argparse.Namespace(**dict(self.CAT, **opts)))

    def world(self, me, admin, doing="following"):
        movement = {"doing": doing, "distance_m": math.dist(me, admin), "closing": True} if doing else None
        self.status = {"state": "in_world", "position": list(me), "nearby": [], "movement": movement,
                       "peers": [{"admin": True, "placed": True, "handle": "owner.test", "position": list(admin),
                                  "facing": [0.0, -1.0]}]}

    def walks(self):
        return [(float(a[1]), float(a[2])) for a in self.calls if a[0] == "walk-to"]

    def count(self, command):
        return sum(a[0] == command for a in self.calls)

    # ---- a follow that cannot get through

    def test_a_follow_standing_still_short_of_the_admin_goes_round_once_blocked_for_has_passed(self):
        cat = self.make()
        self.world((0, 0, 0), (0, 0, -20))  # the admin 20 m north, on level ground
        cat.step()
        self.clock.now += companion.BLOCKED_FOR - 0.5
        cat.step()
        self.assertEqual(self.walks(), [])
        self.clock.now += 1.0
        cat.step()
        # a ROUND to its side (left, facing the admin north: west) and a metre back, then the follow again
        self.assertEqual(self.walks(), [(-3.0, 1.0)])
        self.assertEqual(self.calls[-1], ("follow", "@owner.test", "--distance", "2.5"))

    def test_a_follow_that_keeps_moving_is_never_blocked(self):
        cat = self.make()
        for k in range(10):
            self.world((0, 0, -0.6 * k), (0, 0, -20))
            cat.step()
            self.clock.now += 1.0
        self.assertEqual(self.walks(), [])

    def test_each_new_block_goes_round_the_other_side_one_round_further_out_every_second_try(self):
        cat = self.make()
        # the admin east this time: the step is across the line to them, the metre back along it
        for _ in range(8):
            cat.go_round({"position": [0.0, 0.0, 0.0]}, {"position": [10.0, 0.0, 0.0], "handle": "owner.test"})
        self.assertEqual(self.walks(), [(-1.0, -3.0), (-1.0, 3.0), (-1.0, -6.0), (-1.0, 6.0),
                                        (-1.0, -9.0), (-1.0, 9.0), (-1.0, -9.0), (-1.0, 9.0)])

    def test_a_detour_steps_to_its_own_side_first(self):
        # facing the admin north, the left is west (-X) and the right east (+X)
        me, admin = {"position": [0.0, 0.0, 0.0]}, {"position": [0.0, 0.0, -10.0], "handle": "owner.test"}
        self.make(side="left").go_round(me, admin)
        self.make(side="right").go_round(me, admin)
        self.assertEqual(self.walks(), [(-3.0, 1.0), (3.0, 1.0)])

    def test_reaching_the_admin_starts_the_next_block_afresh(self):
        cat = self.make()
        cat.detours = 3
        self.world((0, 0, 0), (0, 0, -3.0))  # within keep + 1 m
        cat.step()
        self.assertEqual(cat.detours, 0)

    def test_after_give_up_after_detours_it_watches_and_tries_again_once_the_admin_moves_on(self):
        cat = self.make()
        self.world((0, 0, 0), (0, 0, -20))  # fenced off: every way round blocks again
        for _ in range(40):
            cat.step()
            self.clock.now += 2.5
        self.assertEqual(len(self.walks()), companion.GIVE_UP_AFTER)
        self.assertIsNotNone(cat.waiting_for)
        self.assertIn(("face", "@owner.test"), self.calls)
        self.world((0, 0, 0), (2, 0, -20))  # 2 m on: not far enough to try again
        cat.step()
        self.assertIsNotNone(cat.waiting_for)
        self.world((0, 0, 0), (4, 0, -20))
        cat.step()
        self.assertIsNone(cat.waiting_for)
        self.assertEqual(cat.detours, 0)
        self.assertEqual(self.calls[-1], ("follow", "@owner.test", "--distance", "2.5"))

    def test_a_cat_blocked_under_an_admin_up_a_tree_sits_and_watches_and_follows_them_down(self):
        cat = self.make()
        self.world((0, 0, 0), (2, 7, 0))  # 2 m across, 7 m up
        cat.step()
        self.clock.now += companion.BLOCKED_FOR + 0.5
        cat.step()
        self.assertEqual(self.walks(), [])  # it does not go round a trunk to reach someone up it
        self.assertIn(("halt",), self.calls)
        self.assertEqual(self.calls[-1], ("face", "@owner.test"))
        self.world((0, 0, 0), (2, 7, 0), doing=None)
        self.clock.now += 20.0
        cat.step()
        self.assertEqual(self.calls[-1][0], "say")
        self.assertIn(self.calls[-1][1], companion.CAT_LINES["sit"])
        # past GESTURE_EVERY, so only the sat-once rule keeps it from saying it again
        self.clock.now += companion.GESTURE_EVERY + 10.0
        cat.step()
        self.assertEqual(self.calls[-1], ("status",))
        self.world((0, 0, 0), (-2, 7, 0), doing=None)  # round to its other side
        self.clock.now += 20.0
        cat.step()
        self.assertEqual(self.calls[-1], ("face", "@owner.test"))
        self.world((0, 0, 0), (-2, 1.5, 0), doing=None)  # down, within 2 m of its height
        self.clock.now += 1.0
        cat.step()
        self.assertFalse(cat.under)
        self.assertEqual(self.calls[-1], ("follow", "@owner.test", "--distance", "2.5"))

    def test_a_cat_blocked_on_a_hillside_goes_round_rather_than_wait_as_under_a_tree(self):
        cat = self.make()
        self.world((0, 0, 0), (0, 3.5, -10))  # 3.5 m higher but 10 m on: a 19 degree slope, not a trunk
        cat.step()
        self.clock.now += companion.BLOCKED_FOR + 0.5
        cat.step()
        self.assertFalse(cat.under)
        self.assertEqual(len(self.walks()), 1)

    def test_a_cat_stays_under_while_the_admin_is_two_to_three_metres_up(self):
        cat = self.make()
        cat.under = True
        self.world((0, 0, 0), (2, 2.5, 0), doing=None)  # under CLIMB, over CLIMB - 1: still up there
        cat.step()
        self.assertTrue(cat.under)
        self.assertEqual(self.calls[-1], ("face", "@owner.test"))

    def test_a_cat_leaves_under_once_the_admin_is_beyond_near_however_high(self):
        cat = self.make()
        cat.under = True
        self.world((0, 0, 0), (companion.NEAR + 0.5, 10, 0), doing=None)  # steep enough, but too far across
        cat.step()
        self.assertFalse(cat.under)
        self.assertEqual(self.calls[-1], ("follow", "@owner.test", "--distance", "2.5"))

    def test_spot_keeps_to_its_own_side_of_the_admin(self):
        admin = {"position": [0.0, 0.0, 0.0], "facing": [0.0, -1.0]}  # facing north: left is -X, right +X
        for side, sign in (("left", -1.0), ("right", 1.0)):
            agent = self.make(side=side)
            for _ in range(50):
                x, _z = agent.spot(admin, [], (2.5, 5.0))
                self.assertGreater(sign * x, 0.0, side)

    def test_a_factory_on_the_fleet_goes_round_where_a_cat_would_wait_as_it_flies_up(self):
        factory = self.make(**self.FACTORY)
        factory.body = companion.FLEET["hurry"]  # already in the air for the climb
        self.world((0, 0, 0), (2, 7, -9))
        factory.step()
        self.clock.now += companion.BLOCKED_FOR + 0.5
        factory.step()
        self.assertFalse(factory.under)
        self.assertEqual(len(self.walks()), 1)

    # ---- its bodies

    def test_a_refused_wear_is_tried_again_only_after_switch_every_and_stops_nothing(self):
        factory = self.make(**self.FACTORY)
        self.refuse = {"wear": "There is no avatar item named Kairos Skyfactory."}
        self.world((0, 0, 0), (2, 7, -9), doing=None)  # the admin up high: the climb asks for the air
        for _ in range(10):
            factory.step()
            self.clock.now += 1.0
        self.assertEqual(self.count("wear"), 1)
        self.assertEqual(self.count("halt"), 0)
        self.clock.now += companion.SWITCH_EVERY
        factory.step()
        self.assertEqual(self.count("wear"), 2)

    def test_a_wear_refused_as_already_worn_takes_that_body_as_worn(self):
        factory = self.make(**self.FACTORY)
        self.refuse = {"wear": "You are already wearing Kairos Skyfactory."}
        self.world((0, 0, 0), (2, 7, -9), doing=None)
        factory.step()
        self.assertEqual(factory.body, companion.FLEET["hurry"])
        self.clock.now += companion.SWITCH_EVERY + 1.0
        factory.step()
        self.assertEqual(self.count("wear"), 1)

    def test_a_fleet_factory_climbs_into_the_air_only_for_a_steep_rise_near_the_admin(self):
        factory = self.make(**self.FACTORY)
        factory.body = companion.FLEET["walk"]
        me = {"position": [0.0, 0.0, 0.0]}
        self.assertEqual(factory.pick_body(me, {"position": [2.0, 7.0, 0.0]}), companion.FLEET["hurry"])  # a tree
        self.assertIsNone(factory.pick_body(me, {"position": [0.0, 3.5, -10.0]}))  # up a hillside
        self.assertIsNone(factory.pick_body(me, {"position": [0.0, 30.0, -40.0]}))  # far off, on a ridge

    def test_an_admin_on_a_low_beach_is_on_land_for_the_fleet(self):
        factory = self.make(**dict(self.FACTORY, water_level=10.0))
        factory.body = companion.FLEET["walk"]
        me = {"position": [0.0, 11.0, 0.0]}
        self.assertIsNone(factory.pick_body(me, {"position": [3.0, 10.1, 0.0]}))  # on the sand, just over the surface
        self.assertEqual(factory.pick_body(me, {"position": [3.0, 9.0, 0.0]}), companion.FLEET["water"])  # swimming
        # a boat whose admin has come up that beach goes back to legs after DRY_FOR
        factory.body = companion.FLEET["water"]
        beach = {"position": [3.0, 10.4, 0.0]}
        self.assertIsNone(factory.pick_body(me, beach))
        self.clock.now += companion.DRY_FOR + 1.0
        self.assertEqual(factory.pick_body(me, beach), companion.FLEET["walk"])

    def test_a_hop_into_the_air_is_kept_while_the_admin_rests_and_nothing_follows_mid_potter(self):
        factory = self.make(**self.FACTORY)
        factory.body = companion.FLEET["walk"]
        self.world((0, 0, 0), (0, 0, -6), doing=None)
        factory.step()  # the admin only just seen: it follows them
        self.clock.now += 30.0
        follows = self.count("follow")
        with mock.patch.object(companion.random, "choice", lambda seq: "hop" if "hop" in seq else seq[0]):
            factory.potter(self.status, self.status["peers"][0], [])
        self.assertEqual(factory.body, companion.FLEET["hurry"])
        self.clock.now += companion.SWITCH_EVERY + 1.0
        factory.step()
        self.assertEqual(self.count("wear"), 1)  # still in the air: the hop is not undone by the rest
        self.assertEqual(self.count("follow"), follows)
        # the admin moves on and rests again: then the legs come back, without a follow mid-potter
        self.world((0, 0, 0), (0, 0, -9), doing=None)
        self.clock.now += 1.0
        factory.step()
        self.world((0, 0, 0), (0, 0, -9), doing=None)
        self.clock.now += 21.0
        follows = self.count("follow")
        factory.step()
        self.assertEqual(self.count("wear"), 2)
        self.assertEqual(factory.body, companion.FLEET["walk"])
        self.assertEqual(self.count("follow"), follows)

    def test_dry_for_counts_time_clear_of_the_water_without_a_break(self):
        boat = self.make(**dict(self.FACTORY, water_level=10.0))
        boat.body = companion.FLEET["water"]
        clear, edge, admin = {"position": [0.0, 11.0, 0.0]}, {"position": [0.0, 10.5, 0.0]}, {"position": [3.0, 11.0, 0.0]}
        self.assertIsNone(boat.pick_body(clear, admin))
        self.clock.now += 5.0
        self.assertIsNone(boat.pick_body(edge, admin))  # at the water's edge again: neither wet nor dry
        self.clock.now += 1.0
        self.assertIsNone(boat.pick_body(clear, admin))  # clear again: DRY_FOR from now
        self.clock.now += companion.DRY_FOR - 1.0
        self.assertIsNone(boat.pick_body(clear, admin))
        self.clock.now += 2.0
        self.assertEqual(boat.pick_body(clear, admin), companion.FLEET["walk"])

    # ---- its chat and its run

    def test_a_second_gesture_waits_gesture_every(self):
        cat = self.make()
        self.assertTrue(cat.say_gesture("sit"))
        self.clock.now += 100.0
        self.assertFalse(cat.say_gesture("lie"))
        self.clock.now += companion.GESTURE_EVERY
        self.assertTrue(cat.say_gesture("lie"))

    def test_nothing_is_sent_while_the_pause_file_exists(self):
        with tempfile.NamedTemporaryFile() as pause, mock.patch.object(companion, "PAUSE", pause.name):
            self.assertIsNone(companion.ask("follow", "@owner.test"))
        self.assertEqual(self.calls, [])

    def test_a_resume_after_the_pause_forgets_the_stall_the_waits_and_the_admins_last_place(self):
        fd, pause = tempfile.mkstemp()
        os.close(fd)
        self.addCleanup(lambda: os.path.exists(pause) and os.remove(pause))
        cat = self.make(pause_file=pause)
        cat.stall, cat.under, cat.waiting_for = ((0.0, 0.0), self.clock.now), True, (0.0, -20.0)
        cat.last_admin = ((0.0, -20.0), self.clock.now)
        real_sleep = self.clock.sleep

        def sleep(seconds):  # the session hands the agent back during the first paused tick
            if os.path.exists(pause):
                os.remove(pause)
            real_sleep(seconds)

        self.clock.sleep = sleep
        cat.run()  # no daemon: after the pause, 15 unanswered ticks end it
        self.assertEqual((cat.stall, cat.under, cat.waiting_for, cat.last_admin), (None, False, None, None))

    def test_a_world_still_loading_is_waited_for_not_given_up_on(self):
        cat = self.make()
        self.status = {"state": "loading"}
        for _ in range(20):
            cat.step()
        self.assertEqual(cat.misses, 0)

    def test_a_bad_answer_skips_its_tick_and_the_run_goes_on(self):
        cat = self.make()
        self.world((0, 0, 0), (0, 0, -20))
        self.status["position"] = [0.0]  # cut short: xz() cannot read it
        ticks, real_step = [], cat.step

        def step():
            ticks.append(self.clock.now)
            if len(ticks) == 3:
                self.status = None  # then the daemon goes away
            real_step()

        cat.step = step
        cat.run()
        self.assertIn("skipped a tick", self.out.getvalue())
        self.assertEqual(len(ticks), 2 + 15)  # two bad ticks, then 15 unanswered, then it stops

    def test_an_agent_binary_that_cannot_run_counts_as_gone_not_a_crash(self):
        def busy(*args, timeout=None):
            raise OSError(26, "Text file busy")

        with mock.patch.object(companion, "agent", busy):
            self.make().run()
        self.assertIn("the agent is gone", self.out.getvalue())


class FakePlay:
    """The agent as playtest.py meets it: `play check` answers a course `loop` (a start at z 0, gates 1
    and 2 at z 20 and 40, a finish at z 60) and a hunt `gold` (tokens at x 10, 20 and 30); a walk to a
    point plays the world - a walk through the start begins a run, one past a gate passes it, one past
    the finish ends the run, and a walk near a token finds it unless the token is out of reach - and
    `events` hands back what happened, moving the clock by its wait."""

    def __init__(self, clock):
        self.clock, self.calls, self.events = clock, [], []
        self.at = (0.0, -4.0)
        self.run = None  # gates passed while a run goes on
        self.lap = 0
        self.tokens = [{"at": [x, 1.0, 0.0], "found": False} for x in (10.0, 20.0, 30.0)]
        self.out_of_reach = set()
        self.found_before_reset = 0
        self.skip_gate = None  # a gate order the walk goes round instead of through
        self.stuck_at = None  # a z the walk cannot pass

    def push(self, **event):
        self.events.append(dict(event, seq=len(self.events) + 1, at=0))

    def check(self):
        return {"courses": [{"course": "loop", "ready": True, "summary": "1 start, 2 gates, 1 finish",
                             "problems": [], "warnings": [], "starts": [[0.0, 2.0, 0.0]],
                             "gates": [{"order": 2, "at": [0.0, 2.0, 40.0]}, {"order": 1, "at": [0.0, 2.0, 20.0]}],
                             "finishes": [[0.0, 2.0, 60.0]]}],
                "hunts": [{"hunt": "gold", "ready": True, "summary": "3 pieces in the world",
                           "problems": [], "warnings": [], "tokens": [dict(t) for t in self.tokens]}],
                "world_building": False}

    def walk(self, x, z):
        if self.stuck_at is not None and z > self.stuck_at:
            self.at = (x, self.stuck_at)
            return {"kind": "movement_ended", "outcome": "stuck", "distance_left_m": round(z - self.stuck_at, 2)}
        frm = self.at
        if frm[1] < 0.0 <= z:
            self.run = 0
            self.lap += 1
            self.push(kind="run_started", course="loop", gates=2)
        for order, gate_z in ((1, 20.0), (2, 40.0)):
            if self.run is not None and frm[1] < gate_z <= z and order == self.run + 1 and order != self.skip_gate:
                self.run = order
                self.push(kind="gate_passed", course="loop", passed=order, gates=2)
        if self.run is not None and frm[1] < 60.0 <= z:
            if self.run == 2:
                self.push(kind="run_finished", course="loop", seconds=20.0 + self.lap, new_best=self.lap == 1)
                self.run = None
            else:
                self.push(kind="finish_too_early", course="loop", gates_left=2 - self.run)
        for i, token in enumerate(self.tokens):
            if not token["found"] and i not in self.out_of_reach and math.dist((x, z), token["at"][::2]) < 2.0:
                token["found"] = True
                found = sum(t["found"] for t in self.tokens)
                self.push(kind="piece_found", hunt="gold", found=found, pieces=3)
                if found == 3:
                    self.push(kind="hunt_completed", hunt="gold", seconds=12.5, pieces=3, new_best=True)
        self.at = (x, z)
        self.clock.now += 5.0
        return {"kind": "movement_ended", "outcome": "arrived", "distance_left_m": 0.4}

    def __call__(self, *args, timeout=None):
        self.calls.append(args)
        ok = lambda result: {"ok": True, "result": result}  # noqa: E731
        if args[:2] == ("play", "check"):
            return ok(self.check())
        if args[:2] == ("play", "start"):
            if args[2] != "loop":
                return {"ok": False, "error": "no course"}
            if self.run is not None:
                self.push(kind="run_abandoned", course="loop", reason="relocated")
            seq = len(self.events)
            self.run, self.at = None, (0.0, -4.0)
            return ok({"course": "loop", "position": [0.0, 1.0, -4.0], "facing": [0.0, 1.0],
                       "events_seq": seq})
        if args[:2] == ("play", "reset"):
            forgotten = sum(t["found"] for t in self.tokens)
            for token in self.tokens:
                token["found"] = False
            return ok({"name": args[2], "started_over": ["hunt"], "forgotten": forgotten,
                       "events_seq": len(self.events)})
        if args[0] == "walk-to":
            return ok(self.walk(float(args[1]), float(args[2])))
        if args[0] == "drive":
            self.walk(0.0, 70.0)
            return ok({"kind": "movement_ended", "outcome": "driven"})
        if args[0] == "status":
            return ok({"position": [self.at[0], 1.0, self.at[1]]})
        if args[0] == "events":
            since, wait = int(args[2]), float(args[4])
            new = [e for e in self.events if e["seq"] > since]
            if not new:
                self.clock.now += wait
            return ok({"events": new, "next": new[-1]["seq"] if new else since, "missed": 0, "restarted": False})
        raise AssertionError(f"unexpected command {args}")


class Playtest(unittest.TestCase):
    """playtest.py against a fake agent that plays a course and a hunt (#2014)."""

    def setUp(self):
        self.clock = Clock()
        self.agent = FakePlay(self.clock)
        for patch in (mock.patch.object(playtest, "time", self.clock),
                      mock.patch.object(playtest.agentlib, "agent", self.agent)):
            patch.start()
            self.addCleanup(patch.stop)

    def play(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = playtest.main(list(argv))
        return code, out.getvalue()

    def walks(self):
        return [(float(a[1]), float(a[2])) for a in self.agent.calls if a[0] == "walk-to"]

    def test_a_course_is_run_from_its_start_through_each_gate_in_order_and_timed(self):
        code, out = self.play("course", "loop", "--runs", "2")
        self.assertEqual(code, 0, out)
        self.assertIn("run 1: 21.000 s (new best)", out)
        self.assertIn("run 2: 22.000 s", out)
        self.assertIn("best: 21.000 s (2 of 2 runs finished)", out)
        self.assertEqual(sum(a[:2] == ("play", "start") for a in self.agent.calls), 2)
        # gate 1 before gate 2, whatever order `play check` lists them in, each aimed past by --past
        self.assertEqual(self.walks()[:3], [(0.0, 20.0 + playtest.PAST), (0.0, 40.0 + playtest.PAST),
                                            (0.0, 60.0 + playtest.PAST)])

    def test_a_run_that_misses_a_gate_says_which_and_has_no_time(self):
        self.agent.skip_gate = 2
        code, out = self.play("course", "loop", "--patience", "4")
        self.assertEqual(code, 1, out)
        self.assertIn("run 1: not finished - passed 1 of 2 gates, missed gate 2; the finish was entered "
                      "with 1 gates left", out)
        self.assertIn("best: none", out)

    def test_a_stuck_walk_ends_the_run_there_and_says_how_far_short(self):
        self.agent.stuck_at = 30.0
        code, out = self.play("course", "loop", "--patience", "4")
        self.assertEqual(code, 1, out)
        self.assertIn("missed gate 2; the walk to gate 2 ended stuck", out)
        self.assertEqual(len(self.walks()), 2, "no leg after the stuck one")

    def test_a_run_ended_by_the_next_start_is_not_this_runs_ending(self):
        # The second run's start-over abandons nothing of its own: the first run finished.
        self.agent.run = 0  # a run of the course already going before the first start
        code, out = self.play("course", "loop")
        self.assertEqual(code, 0, out)
        self.assertIn("run 1: 21.000 s", out)

    def test_keys_drive_the_run_instead_of_walking(self):
        code, out = self.play("course", "loop", "--keys", "W@6 W+D@0.4")
        self.assertEqual(code, 0, out)
        self.assertIn(("drive", "W@6", "W+D@0.4", "--wait"), self.agent.calls)
        self.assertEqual(self.walks(), [])

    def test_an_unknown_course_names_the_ones_there_are(self):
        with self.assertRaises(SystemExit) as stop:
            self.play("course", "Ridge")
        self.assertIn("'loop'", str(stop.exception))

    def test_a_hunt_is_started_over_and_walked_nearest_first(self):
        self.agent.tokens[0]["found"] = True  # found before: the reset forgets it
        code, out = self.play("hunt", "gold")
        self.assertEqual(code, 0, out)
        self.assertIn(("play", "reset", "gold"), self.agent.calls)
        self.assertIn("gold: found 3 of 3 tokens", out)
        self.assertIn("time: 12.500 s (new best)", out)
        # nearest first, each walk aimed a little past its token
        walks = self.walks()
        self.assertEqual(len(walks), 3)
        for (x, z), token_x in zip(walks, (10.0, 20.0, 30.0)):
            self.assertTrue(token_x < x <= token_x + playtest.PAST + 0.01 and abs(z) < 1.0, walks)

    def test_a_token_out_of_reach_is_named_and_the_hunt_has_no_time(self):
        self.agent.out_of_reach = {1}
        code, out = self.play("hunt", "gold")
        self.assertEqual(code, 1, out)
        self.assertIn("gold: found 2 of 3 tokens", out)
        self.assertIn("UNREACHABLE: token at (20.00, 0.00) - the walk ended arrived 0.4 m short", out)
        self.assertIn("time: none", out)


class FakeRoute:
    """The agent as playtest.py's route meets it (#2021): `play check` answers three plates on a line
    (x 10, 20 and 30) of the game Tower, whose door hides as the visit begins; entering the plates in
    order fires its rules and shows the door, entering one out of order fires the wrong step. A plate
    in `out_of_reach` stops the walk short of it; one in `crowded` ends the walk stuck, but in it."""

    def __init__(self, clock):
        self.clock, self.calls, self.events = clock, [], []
        self.at = (0.0, 0.0)
        self.next_plate = 1
        self.hidden = [{"piece": "door", "game": "Tower"}]
        self.out_of_reach = set()
        self.crowded = set()
        self.delay = 0.0  # seconds after an arrival its events are written
        self.pending = []  # (due, event), written once the clock passes due

    def push(self, **event):
        self.pending.append((self.clock.now + self.delay, event))

    def write_due(self):
        due = [event for at, event in self.pending if at <= self.clock.now]
        self.pending = [(at, event) for at, event in self.pending if at > self.clock.now]
        for event in due:
            self.events.append(dict(event, seq=len(self.events) + 1, at=0))

    def walk(self, x, z):
        plate = round(x / 10.0)
        if plate in self.out_of_reach:
            return {"kind": "movement_ended", "outcome": "stuck", "distance_left_m": 3.0}
        self.at = (x, z)
        self.clock.now += 5.0
        if plate == self.next_plate:
            self.push(kind="rule_fired", game="Tower", rule=plate + 1, wrong=False)
            if plate == 1:
                self.push(kind="timer_started", timer="escape", seconds=90)
            if plate == 3:
                self.push(kind="timer_stopped", timer="escape")
                self.hidden = []
            self.next_plate += 1
        else:
            self.push(kind="rule_fired", game="Tower", rule=2, wrong=True)
            self.next_plate = 1
        if plate in self.crowded:
            self.at = (x - 0.5, z)
            return {"kind": "movement_ended", "outcome": "stuck", "distance_left_m": 0.54}
        return {"kind": "movement_ended", "outcome": "arrived", "distance_left_m": 0.4}

    def __call__(self, *args, timeout=None):
        self.calls.append(args)
        self.write_due()
        ok = lambda result: {"ok": True, "result": result}  # noqa: E731
        if args[:2] == ("play", "check"):
            return ok({"courses": [], "hunts": [], "games": [],
                       "areas": [{"area": f"plate_{i}", "at": [[10.0 * i, 0.5, 0.0]],
                                  "inside": abs(self.at[0] - 10.0 * i) <= 1.0} for i in (1, 2, 3)]
                       + [{"area": "unplaced", "at": [], "inside": False}],
                       "world_building": False})
        if args[:2] == ("play", "reset"):
            self.next_plate, self.hidden = 1, [{"piece": "door", "game": "Tower"}]
            return ok({"name": args[2], "started_over": ["game"], "forgotten": 0,
                       "events_seq": len(self.events)})
        if args[0] == "walk-to":
            return ok(self.walk(float(args[1]), float(args[2])))
        if args[0] == "status":
            return ok({"position": [self.at[0], 1.0, self.at[1]], "play": {"hidden": self.hidden}})
        if args[0] == "events":
            since = int(args[2])
            new = [e for e in self.events if e["seq"] > since]
            return ok({"events": new, "next": new[-1]["seq"] if new else max(since, len(self.events)),
                       "missed": 0, "restarted": False})
        raise AssertionError(f"unexpected command {args}")


class PlaytestRoute(unittest.TestCase):
    """playtest.py route against a fake agent playing the Tower's plates (#2021)."""

    def setUp(self):
        self.clock = Clock()
        self.agent = FakeRoute(self.clock)
        for patch in (mock.patch.object(playtest, "time", self.clock),
                      mock.patch.object(playtest.agentlib, "agent", self.agent)):
            patch.start()
            self.addCleanup(patch.stop)

    def play(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = playtest.main(list(argv))
        return code, out.getvalue()

    def test_a_route_reports_each_legs_rules_timers_and_what_is_hidden(self):
        code, out = self.play("route", "plate_1", "plate_2", "plate_3", "--reset", "Tower")
        self.assertEqual(code, 0, out)
        self.assertIn(("play", "reset", "Tower"), self.agent.calls)
        self.assertIn("Tower: started over (game)", out)
        self.assertIn("leg 1: plate_1 - reached\n  Tower rule 2\n  timer escape started: 90 s\n"
                      "  hidden after: door (Tower)", out)
        self.assertIn("leg 3: plate_3 - reached\n  Tower rule 4\n  timer escape stopped\n"
                      "  hidden after: nothing", out)
        self.assertIn("reached 3 of 3 areas", out)
        walks = [(float(a[1]), float(a[2])) for a in self.agent.calls if a[0] == "walk-to"]
        self.assertEqual(walks, [(10.0, 0.0), (20.0, 0.0), (30.0, 0.0)])

    def test_a_leg_waits_for_the_rules_set_off_after_arrival(self):
        # The rules fire half a second after a walk ends; the walk's own ending is already written,
        # so only a sleep before the read keeps them in their leg (#2021 critic L7).
        self.agent.delay = 0.5
        code, out = self.play("route", "plate_1", "plate_2")
        self.assertEqual(code, 0, out)
        self.assertIn("leg 1: plate_1 - reached\n  Tower rule 2\n  timer escape started: 90 s\n", out)
        self.assertIn("leg 2: plate_2 - reached\n  Tower rule 3\n", out)

    def test_with_no_settle_a_late_rule_lands_in_the_next_leg(self):
        self.agent.delay = 0.5
        code, out = self.play("route", "plate_1", "plate_2", "--settle", "0")
        self.assertEqual(code, 0, out)
        self.assertIn("leg 1: plate_1 - reached\n  hidden after: door (Tower)", out)
        self.assertIn("leg 2: plate_2 - reached\n  Tower rule 2\n  timer escape started: 90 s\n", out)

    def test_a_wrong_step_is_reported_as_one(self):
        code, out = self.play("route", "plate_2")
        self.assertEqual(code, 0, out)
        self.assertNotIn(("play", "reset"), [a[:2] for a in self.agent.calls])
        self.assertIn("leg 1: plate_2 - reached\n  Tower rule 2 on a wrong step", out)

    def test_a_leg_not_reached_says_how_and_fails_the_route(self):
        self.agent.out_of_reach = {2}
        code, out = self.play("route", "plate_1", "plate_2")
        self.assertEqual(code, 1, out)
        self.assertIn("leg 2: plate_2 - NOT REACHED: the walk ended stuck 3.0 m short", out)
        self.assertIn("reached 1 of 2 areas", out)

    def test_a_walk_that_ends_stuck_inside_its_area_reached_it(self):
        self.agent.crowded = {2}
        code, out = self.play("route", "plate_1", "plate_2")
        self.assertEqual(code, 0, out)
        self.assertIn("leg 2: plate_2 - reached, though the walk ended stuck 0.54 m short\n  Tower rule 3\n", out)
        self.assertIn("reached 2 of 2 areas", out)

    def test_an_unknown_or_unplaced_area_is_refused_before_any_walk(self):
        for area, said in (("plate_9", "'plate_1', 'plate_2', 'plate_3', 'unplaced'"),
                           ("unplaced", "not placed one by one")):
            with self.assertRaises(SystemExit) as stop:
                self.play("route", area)
            self.assertIn(said, str(stop.exception))
        self.assertFalse([a for a in self.agent.calls if a[0] == "walk-to"])


class AgentTimeout(unittest.TestCase):
    """agentlib.agent's timeout: a hung command must not hang the tool that sent it."""

    def test_a_command_past_its_timeout_is_killed_and_answers_not_ok(self):
        with tempfile.TemporaryDirectory() as d:
            slow = os.path.join(d, "agent")
            with open(slow, "w") as fh:
                fh.write("#!/bin/sh\nexec sleep 5\n")
            os.chmod(slow, 0o755)
            started = time.monotonic()
            with mock.patch.object(agentlib, "AGENT", slow):
                answer = agentlib.agent("status", timeout=0.3)
        self.assertFalse(answer["ok"])
        self.assertLess(time.monotonic() - started, 3.0)

if __name__ == "__main__":
    unittest.main()
