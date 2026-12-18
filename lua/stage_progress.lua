-- Shared installer progress strip. The operation runner supplies every frame.
return function(lvgl, parent, spec)
  local function strip(owner, x, y, width, color)
    local object = lvgl.Object(owner, {
      x = x, y = y, w = width, h = 4, radius = 2, pad_all = 0,
      border_width = 0, outline_width = 0, shadow_width = 0,
      bg_color = color, bg_opa = lvgl.OPA(100),
    })
    object:clear_flag(lvgl.FLAG.SCROLLABLE)
    object:clear_flag(lvgl.FLAG.CLICKABLE)
    return object
  end
  local rail = strip(parent, spec.x, spec.y, spec.w, spec.track)
  local fill = strip(rail, 0, 0, 1, spec.active)
  rail:add_flag(lvgl.FLAG.HIDDEN)
  local shown, target = 0, 0
  local function paint()
    if shown > 0 then
      fill:set { w = shown }
      fill:clear_flag(lvgl.FLAG.HIDDEN)
    else
      fill:add_flag(lvgl.FLAG.HIDDEN)
    end
  end
  return {
    begin = function()
      shown, target = 0, 0
      fill:set { bg_color = spec.active }
      paint()
      rail:clear_flag(lvgl.FLAG.HIDDEN)
    end,
    steps = function(done, total)
      target = math.floor(spec.w * done / total)
    end,
    tick = function()
      if shown >= target then return end
      shown = shown + math.max(1, math.ceil((target - shown) / 3))
      paint()
    end,
    dismiss = function()
      shown, target = 0, 0
      rail:add_flag(lvgl.FLAG.HIDDEN)
      paint()
    end,
    finish = function(ok)
      shown = ok and spec.w or target
      fill:set { bg_color = ok and spec.active or spec.error }
      paint()
    end,
  }
end
