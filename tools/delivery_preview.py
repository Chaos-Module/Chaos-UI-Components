# SPDX-License-Identifier: Apache-2.0
"""Render the initial state of the shared Lua panel for the watchface picker."""
from pathlib import Path

from lupa import LuaRuntime
from PIL import Image, ImageDraw, ImageFont

COMPONENT = Path(__file__).resolve().parents[1] / "lua" / "delivery.lua"


def layout(spec, *, confirm=False):
    """Collect the same objects the Lua component would submit to LVGL."""
    lua = LuaRuntime()
    capture = lua.eval("""
    function(mount, spec, confirm)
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
      local lv = {Object=make, Label=make, Image=make, OPA=tonumber, Font=function(_,px) return px end,
        ALIGN={CENTER=1}, FLAG={SCROLLABLE=1, CLICKABLE=2, EVENT_BUBBLE=3}}
      local open
      mount(lv, function(_, node, action)
        if node.style.y==402 then open=action end
        return true
      end, spec, function() error("preview touched") end)
      if confirm then open() end
      return items
    end
    """)
    items = capture(lua.execute(COMPONENT.read_text(encoding="utf-8")), lua.table_from(spec), confirm)
    return [items[i] for i in range(1, len(items) + 1)]


def render(spec, font_path, *, confirm=False):
    nodes = layout(spec, confirm=confirm)
    root = nodes[0].style
    canvas = Image.new("RGB", (root.w, root.h))
    draw = ImageDraw.Draw(canvas)
    for node in nodes:
        style = node.style
        if node.parent and node.parent.style.y >= root.h:
            continue
        if style.src:
            canvas.paste(confirmation())
            continue
        if style.text is None:
            if not style.bg_opa or style.y >= root.h:
                continue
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


def confirmation():
    """P67 confirmation background. The Lua panel owns all live text and taps."""
    image = Image.new("RGB", (336*4, 480*4))
    draw = ImageDraw.Draw(image)
    def rect(bounds, radius, color):
        draw.rounded_rectangle(tuple(v*4 for v in bounds), radius*4, fill=color)

    def stroke(points, width, color):
        draw.line([(4*x, 4*y) for x, y in points], fill=color, width=4*width, joint="curve")
        for x, y in points:
            r = width*2
            draw.ellipse((4*x-r, 4*y-r, 4*x+r, 4*y+r), fill=color)

    def trash(x, y, scale, color):
        for points in [[(-23,-15),(23,-15)], [(-11,-15),(-9,-27),(9,-27),(12,-15)],
                       [(-19,-14),(-17,22),(-15,24),(15,24),(17,22),(19,-14)]]:
            stroke([(x+a*scale,y+b*scale) for a,b in points], round(6*scale), color)
    for x, border, fill in [(6,"#333333","#222222"),(258,"#fa3030","#dd141b")]:
        rect((x,6,x+72,78),36,border)
        rect((x+3,9,x+69,75),33,fill)
    stroke([(45,32),(35,42),(45,52)],6,"white")
    trash(294,42,0.53,"white")
    rect((104,146,232,274),40,"#262626")
    trash(168,211,1,"#a8a8a8")
    return image.resize((336,480), Image.Resampling.LANCZOS)
