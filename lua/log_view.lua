-- Shared watchface log viewport (Apache-2.0). Owned by the parent page.
return function(lvgl, parent, spec)
  local viewport = lvgl.Object(parent, {
    x = spec.x, y = spec.y, w = spec.w, h = spec.h,
    bg_opa = lvgl.OPA(0), border_width = 0, outline_width = 0,
    pad_all = 0, radius = 0, shadow_width = 0,
  })
  viewport:add_flag(lvgl.FLAG.SCROLLABLE)
  viewport:add_flag(lvgl.FLAG.CLICKABLE)
  local label = lvgl.Label(viewport, {
    x = 0, y = 0, w = spec.w, text = "暂无日志",
    text_font = spec.font, text_color = spec.color,
  })
  label:clear_flag(lvgl.FLAG.SCROLLABLE)
  label:clear_flag(lvgl.FLAG.CLICKABLE)
  return {
    set_text = function(_, text) label:set { text = text } end,
    viewport = viewport, label = label,
  }
end
