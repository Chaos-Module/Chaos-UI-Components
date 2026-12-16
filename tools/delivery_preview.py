# SPDX-License-Identifier: Apache-2.0
"""Render the initial state of the shared Lua panel for the watchface picker."""
from pathlib import Path

from lupa import LuaRuntime
from PIL import Image, ImageDraw, ImageFont

COMPONENT = Path(__file__).resolve().parents[1] / "lua" / "delivery.lua"


def layout(spec):
    """Collect the same objects the Lua component would submit to LVGL."""
    lua = LuaRuntime()
    capture = lua.eval("""
    function(mount, spec)
      local items = {}
      local function make(parent, style)
        local obj = {parent=parent, style=style}
        function obj:clear_flag() end
        function obj:add_flag() end
        function obj:set(update)
          for key, value in pairs(update) do self.style[key]=value end
        end
        items[#items+1]=obj
        return obj
      end
      local lv = {Object=make, Label=make, OPA=tonumber, Font=function(_,px) return px end,
        ALIGN={CENTER=1}, FLAG={SCROLLABLE=1, CLICKABLE=2, EVENT_BUBBLE=3}}
      mount(lv, function() return true end, spec, function() error("preview touched") end)
      return items
    end
    """)
    items = capture(lua.execute(COMPONENT.read_text(encoding="utf-8")), lua.table_from(spec))
    return [items[i] for i in range(1, len(items) + 1)]


def render(spec, font_path):
    nodes = layout(spec)
    root = nodes[0].style
    canvas = Image.new("RGB", (root.w, root.h))
    draw = ImageDraw.Draw(canvas)
    for node in nodes:
        style = node.style
        if style.text is None:
            rect = (style.x, style.y, style.x + style.w - 1, style.y + style.h - 1)
            draw.rounded_rectangle(rect, style.radius, fill=f"#{style.bg_color:06x}")
            continue
        parent = node.parent.style
        font = ImageFont.truetype(str(font_path), style.text_font)
        if style.align:
            position = (parent.x + parent.w // 2 + style.align.x_ofs,
                        parent.y + parent.h // 2 + style.align.y_ofs)
            anchor = "mm"
        else:
            # LVGL places these labels at the top of a MiSans line box.
            position = (parent.x + style.x, parent.y + style.y + round(style.text_font * 0.65))
            anchor = "lm"
        draw.text(position, style.text, font=font, fill=f"#{style.text_color:06x}", anchor=anchor)
    return canvas
