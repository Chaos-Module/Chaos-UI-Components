-- SPDX-License-Identifier: Apache-2.0
-- A single-screen watchface. The caller owns lifetime and the delivery job.
return function(lv, bind, spec, submit)
  local function box(parent, y, h, fill)
    local obj = lv.Object(parent, {
      x=parent and 6 or 0, y=y, w=parent and 324 or 336, h=h,
      pad_all=0, radius=parent and 36 or 0, border_width=0, shadow_width=0,
      bg_opa=lv.OPA(100), bg_color=fill
    })
    obj:clear_flag(lv.FLAG.SCROLLABLE)
    obj:clear_flag(lv.FLAG.CLICKABLE)
    return obj
  end
  local function label(parent, value, size, y, color, center)
    local style = {text=value, text_font=lv.Font("MiSans-Regular",size),
      text_color=color, pad_all=0, border_width=0}
    if center then style.align={type=lv.ALIGN.CENTER,x_ofs=0,y_ofs=y}
    else style.x=20; style.y=y end
    local node=lv.Label(parent,style)
    node:clear_flag(lv.FLAG.CLICKABLE)
    return node
  end
  local root=box(nil,0,480,0)
  root:add_flag(lv.FLAG.CLICKABLE)
  root:add_flag(lv.FLAG.EVENT_BUBBLE)
  label(root,spec.title,32,-195,0xffffff,true)
  local function info(y, title, detail)
    local row=box(root,y,112,0x262626)
    label(row,title,32,14,0xffffff)
    return label(row,detail,28,61,0xa8a8a8)
  end
  info(86,spec.product,spec.target)
  local status=info(206,spec.caption,spec.initial)
  local action=box(root,326,106,0x2478f5)
  label(action,spec.action,32,0,0xffffff,true)
  local function display(message,failed)
    status:set{text=message,text_color=failed and 0xff7777 or 0xa8a8a8}
  end
  local function enabled(on)
    if on then action:add_flag(lv.FLAG.CLICKABLE)
    else action:clear_flag(lv.FLAG.CLICKABLE) end
    action:set{bg_color=on and 0x2478f5 or 0x262626}
  end
  local bound=bind(lv,action,function() submit(display,enabled) end)
  enabled(bound)
  if not bound then display("当前表盘不支持点击",true) end
  return root
end
