-- SPDX-License-Identifier: Apache-2.0
-- Shared Lua/LVGL presenter. The owner supplies the display and the frame clock.
return function(lv, profile, asset)
  local M = {}
  local w,h = profile.width,profile.height
  local fonts = {}
  local floor, min, max = math.floor, math.min, math.max
  local function round(x) return floor(x+0.5) end
  local function clamp(t) return max(0,min(1,t)) end
  local function alpha(t) return lv.OPA(round(clamp(t)*100)) end
  local function passive(n)
    n:clear_flag(lv.FLAG.SCROLLABLE)
    n:clear_flag(lv.FLAG.CLICKABLE)
    return n
  end
  local function box(p,x,y,width,height,fill,r)
    return passive(lv.Object(p,{
      x=x,y=y,w=width,h=height,bg_color=fill or 0,bg_opa=alpha(fill and 1 or 0),
      pad_all=0,radius=r or 0,outline_width=0,border_width=0,shadow_width=0,
    }))
  end
  local function label(p,x,y,value,pt,color,center)
    if not fonts[pt] then fonts[pt]=lv.Font(profile.font,pt) end
    local style={text=value,text_font=fonts[pt],text_color=color or 0xffffff,
      pad_all=0,border_width=0,shadow_width=0,outline_width=0}
    if center then
      style.align={type=lv.ALIGN.CENTER,x_ofs=x,y_ofs=y}
    else
      style.x=x
      style.y=y
    end
    return passive(p:Label(style))
  end
  local function image(p,name,x,y)
    return passive(lv.Image(p,{x=x,y=y,src=asset..name..".bin",
      zoom=lv.IMG_ZOOM_NONE,border_width=0,outline_width=0,pad_all=0,shadow_width=0}))
  end
  function M.root()
    local root=box(nil,0,0,w,h,0)
    root:add_flag(lv.FLAG.CLICKABLE)
    root:add_flag(lv.FLAG.EVENT_BUBBLE)
    return root
  end
  function M.surface(parent)
    return box(parent,0,0,w,h,0)
  end
  function M.shade(parent)
    return box(parent,0,0,w,h,nil)
  end
  function M.push(lower,veil,upper,progress)
    -- PagePush uses a third-width retreat. Both ends are hard stops.
    local t=clamp(progress)
    lower:set{x=-round(w/3*t)}
    veil:set{bg_opa=alpha(t*148/255)}
    upper:set{x=round((1-t)*w)}
  end
  function M.header(parent,icon)
    image(parent,"fade",0,0)
    return image(parent,icon,round((w-profile.capWidth)/2),profile.capTop)
  end
  function M.footer(parent,icon)
    return image(parent,icon,round((w-profile.capWidth)/2),h-profile.capBottom-profile.capHeight)
  end
  local function toggle(parent,on)
    local rail=box(parent,134,24,50,30,0x555555,15)
    local dot=box(rail,3,3,24,24,0xffffff,12)
    local fixed=image(parent,"toggle",134,24)
    local function draw(t)
      t=clamp(t)
      if t==1 then fixed:clear_flag(lv.FLAG.HIDDEN) else fixed:add_flag(lv.FLAG.HIDDEN) end
      rail:set{bg_color=round(85-49*t)*65536+round(85+35*t)*256+round(85+160*t)}
      dot:set{x=3+round(t*20)}
    end
    draw(on and 1 or 0)
    return draw
  end
  local function radio(parent,selected)
    local ring=box(parent,158,26,25,25,0x2478f5,13)
    local dot=box(ring,4,4,17,17,0xffffff,9)
    local function draw(t)
      if t<=0 then ring:add_flag(lv.FLAG.HIDDEN) return end
      local r=min(14,max(2,round(12*t)))
      ring:clear_flag(lv.FLAG.HIDDEN)
      ring:set{x=170-r,y=38-r,w=2*r+1,h=2*r+1,radius=r+1,bg_opa=alpha(t)}
      local s=max(1,round(r*0.68))
      dot:set{x=r-s,y=r-s,w=s*2+1,h=s*2+1,radius=s+1,bg_opa=alpha(t)}
    end
    draw(selected and 1 or 0)
    return draw
  end
  function M.list(parent,rows,values,bottom)
    local content=box(parent,0,0,w,h,nil)
    local list={items={},content=content}
    local y=profile.first
    for i,row in ipairs(rows) do
      local height=row.group and 44 or row.meter and 103 or row.sub and 90 or 78
      local card=box(content,7,y,w-14,height,not row.group and (row.color or 0x262626) or nil,24)
      local item={node=card,y=y,h=height,row=row}
      list.items[i]=item
      label(card,15,row.sub and 15 or (row.group and 13 or 25),row.title,22)
      if row.sub then item.detail=label(card,15,50,row.sub,19,0xa8a8a8) end
      if row.meter then
        local track=box(card,15,80,169,9,0x484848,5)
        box(track,0,0,round(row.meter*169),9,0xd9d9d9,5)
      elseif row.toggle then
        item.draw=toggle(card,values[row.toggle])
      elseif row.radio then
        item.draw=radio(card,values[row.radio]==i)
      end
      y=y+height+profile.gap
    end
    local length=y-profile.gap+(bottom and 116 or 83)
    list.limit=max(0,length-h)
    content:set{h=max(h,length)}
    local railTop=profile.first-3
    local span=h-railTop-(bottom and 104 or 82)
    local size=round(min(65,max(19,span*0.28*h/length)))
    if list.limit>0 then
      list.bar=box(parent,w-5,railTop,4,size,0xffffff,2)
      list.bar:set{bg_opa=alpha(0)}
    end
    function list.scroll(offset,opacity)
      content:set{y=-round(offset)}
      if list.bar then
        list.bar:set{y=railTop+round((span-size)*clamp(offset/list.limit)),bg_opa=alpha(opacity)}
      end
    end
    return list
  end
  function M.confirm(parent,title,name)
    image(parent,"trash",58,163)
    label(parent,0,40,title,21,nil,true)
    label(parent,0,69,name,21,nil,true)
    M.footer(parent,"delete")
  end
  function M.highlight(item,value)
    local color=item.row.color or 0x262626
    item.node:set{bg_color=value and (item.row.color and 0x565656 or 0x414141) or color}
  end
  function M.reveal(parent,item,scroll)
    local y=item.y-round(scroll)
    local card=box(parent,7,y,w-14,item.h,0x262626,24)
    local text=label(card,15,15,item.row.title,22)
    local sub=label(card,15,50,item.row.sub,19,0xa8a8a8)
    return function(t)
      local u=clamp(t)
      card:set{x=round(7*(1-u)),y=round(y*(1-u)),w=w-round(14*(1-u)),
        h=round(item.h+(h-item.h)*u),radius=round(24*(1-u)),bg_opa=alpha(2-2*u)}
      text:set{text_opa=alpha(1-u*2)}
      sub:set{text_opa=alpha(1-u*2)}
    end
  end
  return M
end
