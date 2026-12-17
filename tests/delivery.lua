-- Run in this repository with Lua 5.3 or later.
local mount, bind = dofile("lua/delivery.lua"), dofile("lua/click.lua")
local nodes, clicks = {}, 0
local function create(p, style)
  local n = {style=style, parent=p}
  function n:clear_flag(f) self[f]=false end
  function n:add_flag(f) self[f]=true end
  function n:set(v) for k,t in pairs(v) do self.style[k]=t end end
  function n:onevent(code,fn) assert(code==7 and not self.click); self.click=fn end
  table.insert(nodes,n)
  return n
end
local lv={Object=create,Label=create,OPA=tonumber,Font=function(_,s) return s end,
  FLAG={SCROLLABLE=1,CLICKABLE=2,EVENT_BUBBLE=3},ALIGN={CENTER=9},EVENT={CLICKED=7}}
lv.Image=create
local root,tick=mount(lv,bind,{clock="09:28",title="a",product="b",caption="c",target="d",
  initial="e",action="f",remove="g",heading="h",question="i",warning="j"},
  function(show,enabled,remove) assert(remove);clicks=clicks+1;show("ok");enabled(false) end)
local function tap(x,y)
  for _,n in ipairs(nodes) do
    if n.click and n.style.x==x and n.style.y==y then return n.click() end
  end
  error("missing control")
end
assert(root[2] and not root[1])
tap(6,402);tick("09:29");tap(6,324);tap(6,6);tap(258,6)
assert(clicks==0 and nodes[2].style.y==0)
tap(6,402);tap(258,6);tap(258,6);tap(6,402)
assert(clicks==1 and nodes[2].style.y==0 and nodes[3].style.text=="09:29")
