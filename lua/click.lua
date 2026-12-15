-- SPDX-License-Identifier: Apache-2.0
-- The caller owns the object and the callback lifetime. Never subscribe twice.
return function(lvgl, object, action)
  local code = lvgl.EVENT and lvgl.EVENT.CLICKED
  local function bind()
    if type(code) == "number" and type(object.onevent) == "function" then
      return object:onevent(code, action)
    end
    if type(object.onClicked) == "function" then
      return object:onClicked(action)
    end
    return false
  end
  -- An exception can happen after registration. Retrying via the other API
  -- could run one user action twice, so only fall back for a missing method.
  local ok, result = pcall(bind)
  return ok and result ~= false
end
