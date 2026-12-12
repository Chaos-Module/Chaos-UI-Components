-- Watchface control visuals. The installer owns scheduling and event lifetime.
local M = {}
local CHANNEL_SCALES = {65536, 256, 1}

local function surface(lvgl, parent, spec)
  local object = lvgl.Object(parent, {
    w = spec.w, h = spec.h, radius = spec.radius, border_width = 0, pad_all = 0,
    shadow_width = 0, shadow_opa = 0, outline_width = 0, align = spec.align,
  })
  object:clear_flag(lvgl.FLAG.SCROLLABLE)
  object:clear_flag(lvgl.FLAG.CLICKABLE)
  return object
end

local function mix(first, last, fraction)
  local result = 0
  for _, scale in ipairs(CHANNEL_SCALES) do
    local a, b = math.floor(first / scale) % 256, math.floor(last / scale) % 256
    result = result + math.floor(a + (b - a) * fraction + 0.5) * scale
  end
  return result
end

function M.switch(lvgl, parent, spec)
  local track = surface(lvgl, parent, {
    w = 78, h = 50, radius = 25,
    align = { type = lvgl.ALIGN.TOP_LEFT, x_ofs = (spec.screen_w or 336) - 104, y_ofs = spec.y },
  })
  local knob = surface(lvgl, track, { w = 42, h = 42, radius = 21 })
  return function(value)
    local t = math.max(0, math.min(value, 1))
    track:set { bg_opa = lvgl.OPA(100), bg_color = mix(spec.track_off, spec.track_on, t) }
    knob:set {
      bg_opa = lvgl.OPA(100), bg_color = mix(spec.knob_off, spec.knob_on, t),
      align = { type = lvgl.ALIGN.LEFT_MID, x_ofs = 4 + math.floor(28 * t + 0.5), y_ofs = 0 },
    }
  end
end

function M.press(lvgl, parent, width, height)
  local inset = width >= 336 and height == 80
  local overlay = surface(lvgl, parent, {
    w = inset and 64 or width, h = inset and 64 or height,
    radius = inset and 32 or math.floor(math.min(width, height) / 2),
    align = { type = lvgl.ALIGN.TOP_LEFT, x_ofs = inset and 8 or 0, y_ofs = inset and 8 or 0 },
  })
  overlay:set { bg_color = 0xFFFFFF, bg_opa = lvgl.OPA(0) }
  return function(value)
    local t = math.max(0, math.min(value, 1))
    overlay:set { bg_opa = lvgl.OPA(math.floor(t * 15 + 0.5)) }
  end
end

function M.track(draw, initial, duration)
  local position, velocity, target = initial, 0, initial
  local dt, omega = 0.016, 5 / duration
  local decay = math.exp(-omega * dt)
  local function settle(value)
    position, velocity, target = value, 0, value
    draw(value)
  end
  draw(initial)
  return {
    settle = settle,
    retarget = function(value) target = value end,
    tick = function()
      local displacement = position - target
      local coefficient = velocity + omega * displacement
      position = target + (displacement + coefficient * dt) * decay
      velocity = (velocity - omega * coefficient * dt) * decay
      if math.abs(position - target) < 0.025 and math.abs(velocity) < 0.6 then
        settle(target)
        return false
      end
      draw(position)
      return true
    end,
    finish = function() settle(target) end,
  }
end

return M
