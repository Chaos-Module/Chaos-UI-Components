-- SPDX-License-Identifier: Apache-2.0
-- Caller owns the timer and the operation. Only the visible page accepts taps.
return function(lv, bind, spec, submit)
  local function box(parent,x,y,w,h,color)
    local o=lv.Object(parent,{x=x,y=y,w=w,h=h,pad_all=0,border_width=0,shadow_width=0,
      radius=w==324 and 36 or 0,bg_color=color or 0,bg_opa=lv.OPA(color and 100 or 0)})
    o:clear_flag(lv.FLAG.SCROLLABLE)
    o:clear_flag(lv.FLAG.CLICKABLE)
    return o
  end
  local function label(parent,text,size,dy,color,left)
    local style={text=text,text_font=lv.Font("MiSans-Regular",size),text_color=color or 0xffffff,
      pad_all=0,border_width=0}
    if left then style.x=20;style.y=dy
    else style.align={type=lv.ALIGN.CENTER,x_ofs=0,y_ofs=dy} end
    local o=lv.Label(parent,style)
    o:clear_flag(lv.FLAG.CLICKABLE)
    return o
  end
  local root=box(nil,0,0,336,480,0)
  root:add_flag(lv.FLAG.CLICKABLE)
  root:add_flag(lv.FLAG.EVENT_BUBBLE)
  local main=box(root,0,0,336,480,0)
  local clock=label(main,spec.clock,24,-217,0x999999)
  label(main,spec.title,32,-184)
  local function info(y,title,detail)
    local card=box(main,6,y,324,112,0x262626)
    label(card,title,32,14,nil,true)
    return label(card,detail,28,61,0xa8a8a8,true)
  end
  info(84,spec.product,spec.target)
  local status=info(204,spec.caption,spec.initial)
  local install=box(main,6,324,324,70,0x2478f5)
  label(install,spec.action,32,0)
  local remove=box(main,6,402,324,70,0xf92525)
  label(remove,spec.remove,32,0)
  local confirm,second,active,ready
  local enabled=true
  local function show(text,failed)
    status:set{text=text,text_color=failed and 0xff7777 or 0xa8a8a8,
      text_font=lv.Font("MiSans-Regular",text==spec.initial and 28 or 24)}
  end
  local function enable(value)
    enabled=value
    for _,node in ipairs({install,remove}) do
      if value then node:add_flag(lv.FLAG.CLICKABLE) else node:clear_flag(lv.FLAG.CLICKABLE) end
    end
  end
  local function finish(accept)
    if not active then return end
    active=false
    confirm:set{y=500}
    main:set{y=0}
    if accept then submit(show,enable,true) end
  end
  local function open()
    if active or not enabled then return end
    if not confirm then
      confirm=box(root,0,500,336,480,0)
      local art=lv.Image(confirm,{x=0,y=0,src=(SCRIPT_PATH or "").."confirm.bin",zoom=lv.IMG_ZOOM_NONE})
      art:clear_flag(lv.FLAG.CLICKABLE)
      second=label(confirm,spec.clock,24,-217,0x999999)
      label(confirm,spec.heading,30,-184)
      label(confirm,spec.question,30,79)
      label(confirm,spec.warning,30,119)
      local back=box(confirm,6,6,72,72)
      local yes=box(confirm,258,6,72,72)
      if not bind(lv,back,function() finish(false) end) or not bind(lv,yes,function() finish(true) end) then
        show("无法绑定确认按钮",true)
        return
      end
      back:add_flag(lv.FLAG.CLICKABLE)
      yes:add_flag(lv.FLAG.CLICKABLE)
      ready=true
    end
    if not ready then return end
    active=true
    main:set{y=500}
    confirm:set{y=0}
  end
  local function install_now()
    if enabled and not active then submit(show,enable,false) end
  end
  enable(bind(lv,install,install_now) and bind(lv,remove,open))
  if not enabled then show("当前表盘不支持点击",true) end
  return root,function(t)
    spec.clock=t
    clock:set{text=t}
    if second then second:set{text=t} end
  end
end
