# SPDX-License-Identifier: Apache-2.0
"""Check that the picker follows the live panel's initial visible nodes."""
from pathlib import Path
import runpy
import unittest

preview = runpy.run_path(str(Path(__file__).resolve().parents[1] / "tools/delivery_preview.py"))


class DeliveryPreview(unittest.TestCase):
    def test_initial_panel_geometry_and_content(self):
        spec = dict(clock="09:28", title="Title", product="Product", target="Target",
                    caption="Status", initial="Waiting", action="Deliver", remove="Remove")
        items = preview["layout"](spec)
        self.assertEqual([item.style.text for item in items if item.style.text], list(spec.values()))
        boxes = [item.style for item in items if not item.style.text]
        self.assertEqual([(b.x, b.y, b.w, b.h, b.radius) for b in boxes],
                         [(0, 0, 336, 480, 0), (0, 0, 336, 480, 0), (6, 84, 324, 112, 36),
                          (6, 204, 324, 112, 36), (6, 324, 324, 70, 36), (6, 402, 324, 70, 36)])
        self.assertEqual(boxes[-2].bg_color, 0x2478F5)
        self.assertEqual([n.style.text_font for n in items if n.style.text], [24, 32, 32, 28, 32, 28, 32, 32])
        self.assertEqual(items[-1].parent.style.y, boxes[-1].y)


if __name__ == "__main__":
    unittest.main()
