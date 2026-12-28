#![forbid(unsafe_code)]
// Deterministic presentation state only: no network, identity, microphone,
// live messaging, persistence, physical control, or permission grants.
pub const RADIX: u8 = 12;
pub const NODE_COUNT: usize = 1_728;
pub const NEXUS: Hsn = Hsn { house: 0, sphere: 0, node: 0 };

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Hsn { pub house: u8, pub sphere: u8, pub node: u8 }
impl Hsn {
    pub const fn new(house:u8,sphere:u8,node:u8)->Option<Self>{
        let nexus=house==0&&sphere==0&&node==0;
        let valid=(1..=12).contains(&house)&&(1..=12).contains(&sphere)&&(1..=12).contains(&node);
        if nexus||valid {Some(Self{house,sphere,node})} else {None}
    }
    pub const fn ordinal(self)->Option<usize>{
        if self.house==0&&self.sphere==0&&self.node==0 {None}
        else if self.house>=1&&self.house<=12&&self.sphere>=1&&self.sphere<=12&&self.node>=1&&self.node<=12 {
            Some(((self.house as usize-1)*144)+((self.sphere as usize-1)*12)+(self.node as usize-1))
        } else {None}
    }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum World { FireflyReach, MarsScientific, MarsVerdant, SecondEarth, Moon, Kepler }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Action { Idle, Create, Compose, MessagePreview, CallPreview, FilePreview, Return }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Pose4 { pub x:i64,pub y:i64,pub z:i64,pub w:i64 }
impl Pose4 {
    // Fictional visual transform only: (x,y,z,w) -> (-w,y,z,x).
    pub const fn warp_lens(self)->Self {Self{x:-self.w,y:self.y,z:self.z,w:self.x}}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Portal {pub from:Pose4,pub to:Pose4,pub progress_q16:u16}
impl Portal {
    pub fn sample(self)->Pose4 {
        fn lerp(a:i64,b:i64,t:u16)->i64 {
            let v=a as i128+((b as i128-a as i128)*t as i128/u16::MAX as i128);
            v.clamp(i64::MIN as i128,i64::MAX as i128) as i64
        }
        Pose4{x:lerp(self.from.x,self.to.x,self.progress_q16),y:lerp(self.from.y,self.to.y,self.progress_q16),z:lerp(self.from.z,self.to.z,self.progress_q16),w:lerp(self.from.w,self.to.w,self.progress_q16)}
    }
}
#[derive(Clone,Copy,Debug,Default,Eq,PartialEq)]
pub struct VoiceConsent {pub captions:bool,pub synthetic_voice:bool,pub microphone:bool,pub live_call:bool}
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct ComicBubble {pub speaker:String,pub line:String,pub expires_at_tick:u64}
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct VoicePreview {pub voice:String,pub line:String}
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct SceneState {
    pub world:World,pub action:Action,pub address:Hsn,pub avatar:Pose4,
    pub portal:Option<Portal>,pub bubble:Option<ComicBubble>,pub voice:Option<VoicePreview>,
    pub consent:VoiceConsent,pub tick:u64,pub scene_revision:u64,
}
impl Default for SceneState {
    fn default()->Self {Self{world:World::FireflyReach,action:Action::Idle,address:NEXUS,avatar:Pose4{x:0,y:0,z:0,w:0},portal:None,bubble:None,voice:None,consent:VoiceConsent::default(),tick:0,scene_revision:0}}
}
#[derive(Clone,Debug,Eq,PartialEq)]
pub enum Event {
    SelectWorld(World),SetAction(Action),SetAddress(Hsn),SetPortal(Option<Portal>),
    ShowBubble(ComicBubble),RequestSyntheticVoice{voice:String,line:String},
    SetConsent(VoiceConsent),AdvanceTo(u64),RevokeOutput,
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum ApplyResult {Applied,HeldInvalidAddress,HeldNoVoiceConsent,IgnoredStaleTick}
impl SceneState {
    pub fn apply(&mut self,event:Event)->ApplyResult {
        match event {
            Event::SelectWorld(v)=>self.world=v,
            Event::SetAction(v)=>self.action=v,
            Event::SetAddress(v)=>{if v.ordinal().is_none()&&v!=NEXUS{return ApplyResult::HeldInvalidAddress;}self.address=v;},
            Event::SetPortal(v)=>{self.portal=v;if let Some(p)=v{self.avatar=p.sample().warp_lens();}},
            Event::ShowBubble(v)=>self.bubble=Some(v),
            Event::RequestSyntheticVoice{voice,line}=>{
                if !self.consent.synthetic_voice{return ApplyResult::HeldNoVoiceConsent;}
                self.voice=Some(VoicePreview{voice,line});
            },
            Event::SetConsent(v)=>self.consent=v,
            Event::AdvanceTo(t)=>{if t<self.tick{return ApplyResult::IgnoredStaleTick;}self.tick=t;if self.bubble.as_ref().is_some_and(|b|b.expires_at_tick<=t){self.bubble=None;}},
            Event::RevokeOutput=>{self.bubble=None;self.voice=None;self.portal=None;self.consent=VoiceConsent::default();self.action=Action::Idle;},
        }
        self.scene_revision=self.scene_revision.saturating_add(1);
        ApplyResult::Applied
    }
}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub struct ViewKey {pub viewer_scope:String,pub rights_revision:u64,pub viewport:(u32,u32),pub render_context:String,pub scene_revision:u64}
#[derive(Default)]
pub struct ViewCache {views:std::collections::BTreeMap<ViewKey,Vec<u8>>}
impl ViewCache {
    pub fn get(&self,key:&ViewKey)->Option<&[u8]>{self.views.get(key).map(Vec::as_slice)}
    pub fn put(&mut self,key:ViewKey,frame:Vec<u8>){self.views.insert(key,frame);}
    pub fn invalidate_viewer(&mut self,scope:&str){self.views.retain(|k,_|k.viewer_scope!=scope);}
    pub fn clear(&mut self){self.views.clear();}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lattice_has_1728_nodes_and_separate_nexus(){
        assert_eq!(Hsn::new(1,1,1).unwrap().ordinal(),Some(0));
        assert_eq!(Hsn::new(12,12,12).unwrap().ordinal(),Some(1727));
        assert_eq!(NEXUS.ordinal(),None);assert_eq!(Hsn::new(0,1,1),None);
    }
    #[test] fn warp_lens_is_exact_permutation(){
        assert_eq!(Pose4{x:1,y:2,z:3,w:4}.warp_lens(),Pose4{x:-4,y:2,z:3,w:1});
    }
    #[test] fn synthetic_voice_requires_its_own_consent(){
        let mut s=SceneState::default();let e=Event::RequestSyntheticVoice{voice:"local-demo".into(),line:"Want to build together?".into()};
        assert_eq!(s.apply(e.clone()),ApplyResult::HeldNoVoiceConsent);
        s.apply(Event::SetConsent(VoiceConsent{captions:true,synthetic_voice:true,microphone:false,live_call:false}));
        assert_eq!(s.apply(e),ApplyResult::Applied);
    }
    #[test] fn revoke_clears_ephemeral_output(){
        let mut s=SceneState::default();s.apply(Event::ShowBubble(ComicBubble{speaker:"visitor".into(),line:"Hello".into(),expires_at_tick:5}));
        s.apply(Event::SetConsent(VoiceConsent{captions:true,synthetic_voice:true,microphone:false,live_call:false}));
        s.apply(Event::RequestSyntheticVoice{voice:"local".into(),line:"Hello".into()});s.apply(Event::RevokeOutput);
        assert!(s.bubble.is_none());assert!(s.voice.is_none());assert_eq!(s.consent,VoiceConsent::default());
    }
}
