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
local r=mount(lv,bind,{title="a",product="b",caption="c",target="d",initial="e",action="f"},
  function(show,enabled) clicks=clicks+1;show("ok");enabled(false) end)
assert(r[2] and not r[1] and nodes[3].style.y==86 and nodes[6].style.y==206)
assert(nodes[9].style.h==106 and nodes[9][2] and not nodes[10][2])
nodes[9].click()
assert(clicks==1 and nodes[8].style.text=="ok" and not nodes[9][2])
