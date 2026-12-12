//! Non-scrolling children of the host's system overlay.
use super::*;

pub unsafe fn surface(b:&Backend, parent:*mut c_void, w:i32,h:i32,r:i32,color:u32, hit:bool)->*mut c_void {
    if parent.is_null() {return core::ptr::null_mut()}
    let obj=(b.object_create)(parent);
    if !obj.is_null(){
        (b.object_flatten)(obj);
        (b.object_clear_flag)(obj, FLAG_SCROLLABLE|FLAG_CLICKABLE|FLAG_EVENT_BUBBLE|0x180);
        (b.object_set_size)(obj,w,h);
        (b.object_set_radius)(obj,r);
        (b.object_set_bg)(obj,color);
        if hit {(b.object_add_flag)(obj,FLAG_CLICKABLE);}
    }
    obj
}

#[derive(Clone,Copy)]
pub struct Ring { pub root:*mut c_void, marks:[*mut c_void;16] }
impl Ring {
    pub unsafe fn create(b:&Backend,parent:*mut c_void,d:i32,hit:bool)->Option<Self>{
        let root=surface(b,parent,d,d,d/2,0x262626,hit);
        if root.is_null() {return None}
        let mut ring=Self{root,marks:[core::ptr::null_mut();16]};
        for m in &mut ring.marks {*m=surface(b,root,4,4,2,0x32d583,false);}
        ring.draw(b,d,0);
        Some(ring)
    }
    pub unsafe fn draw(self,b:&Backend,d:i32,percent:u32){
        const UNIT:[(i32,i32);16]=[(0,-100),(38,-92),(71,-71),(92,-38),(100,0),(92,38),(71,71),(38,92),
            (0,100),(-38,92),(-71,71),(-92,38),(-100,0),(-92,-38),(-71,-71),(-38,-92)];
        (b.object_set_size)(self.root,d,d);
        (b.object_set_radius)(self.root,d/2);
        let radius=(d/2-4).max(0);
        for (i,m) in self.marks.iter().copied().enumerate(){
            if m.is_null(){continue;}
            let (x,y)=UNIT[i];
            (b.object_align)(m,ALIGN_CENTER,x*radius/100,y*radius/100);
            (b.object_set_bg)(m,if i*100 < percent as usize*16 {0x32d583}else{0x505050});
        }
    }
}

pub unsafe fn chip(b:&Backend,parent:*mut c_void,text:&[u8],width:i32,hit:bool)->*mut c_void{
    let obj=surface(b,parent,width,60,30,0x262626,hit);
    if !obj.is_null(){
        let l=label(b,obj,LabelSpec{text,size:24,centered:true,..Default::default()});
        if !l.is_null(){(b.object_align)(l,ALIGN_CENTER,0,0);}
    }
    obj
}
