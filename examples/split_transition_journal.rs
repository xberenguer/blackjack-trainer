//! Read-only public-button split-flow journal. No forged cards or engine state.
use stardust_blackjack::{app::App, engine::Phase, round::{RoundCanvas,RoundRenderer},training::Mode};
use std::{fs::{self,File},io::Write,path::PathBuf};
struct Flow {a:Box<App>,r:RoundRenderer,f:Box<RoundCanvas>,now:u32,out:PathBuf,log:File,last:String,serial:usize,stage:String,shots:bool}
fn hash(p:&[u16])->u64 {p.iter().fold(0xcbf29ce484222325,|a,b|(a ^ u64::from(*b)).wrapping_mul(0x100000001b3))}
impl Flow {
 fn new(seed:u64,round:bool,fast:bool,guide:bool,root:&std::path::Path,shots:bool)->Self {
  let out=root.join(format!("{}-seed{seed}-{}-{}",if round {"round"}else{"stick"},if fast{"fast"}else{"normal"},if guide{"guide"}else{"off"}));fs::create_dir_all(&out).unwrap();
  let mut a=Box::new(if round{App::new_waveshare175c(seed)}else{App::new_sticks3(seed)});a.fast_mode=fast;a.training.mode=if guide{Mode::Guide}else{Mode::Off};
  let log=File::create(out.join("journal.tsv")).unwrap();Self{a,r:RoundRenderer::new(),f:Box::new(RoundCanvas::EMPTY),now:0,out,log,last:String::new(),serial:0,stage:"start".into(),shots}
 }
 fn render(&mut self){if !self.a.dirty{return}self.a.render();self.r.render(&self.a,&mut self.f);assert!(self.a.game.invariant());let g=&self.a.game;
  let key=format!("{}\t{:?}\tactive={}\thands={}\tbusy={}\tcentral={}\taux={}\tholeHidden={}\t{:016x}\t{:016x}\t{:?}\t{}",self.a.view_name(),g.phase,g.active,g.hand_count,self.a.is_busy(),self.r.info.player_cards,self.r.info.seat_cards,self.r.info.hidden_hole,hash(&self.a.frame.pixels),hash(&self.f.pixels),g.hands[..g.hand_count].iter().map(|h|(h.cards(),h.total(),h.done,h.doubled,h.bet,h.returned,h.outcome)).collect::<Vec<_>>(),g.message);
  if key!=self.last{writeln!(self.log,"{}\t{}\t{}",self.now,self.stage,key).unwrap();
   if self.shots && self.a.view_name()=="Table" && (self.a.game.hand_count>1) {let (p,w,h)=if self.a.round_display{(self.f.pixels.as_slice(),466,466)}else{(self.a.frame.pixels.as_slice(),240,135)};ppm(self.out.join(format!("{:03}-{}-{}.ppm",self.serial,self.now,self.stage)),p,w,h);self.serial+=1;}
   self.last=key;
  }
 }
 fn buttons(&mut self,mask:u8,dt:u32){self.now+=dt;self.a.buttons([mask&1!=0,mask&2!=0],self.now);self.render()}
 fn tap(&mut self,m:u8){self.buttons(m,1);self.buttons(0,1)}
 fn hold(&mut self,m:u8){self.buttons(m,1);self.buttons(m,850);self.buttons(0,1)}
 fn tick(&mut self,dt:u32){self.now+=dt;self.a.tick(self.now);self.render()}
 fn quiet(&mut self){for _ in 0..600{if !self.a.is_busy(){return}self.tick(25)}panic!("busy timeout")}
 fn start(&mut self){self.tap(1);self.tap(1);self.quiet();if self.a.game.phase==Phase::Insurance{self.tap(1);self.quiet()}}
 fn action(&mut self,label:&str){self.stage=format!("menu-{label}");self.hold(2);assert_eq!(self.a.view_name(),"Menu");for _ in 0..40{if self.a.menu_item()==label{self.stage=label.into();self.tap(1);return}self.tap(2)}panic!("missing {label}")}
 fn settle(&mut self){for i in 0..20{self.quiet();match self.a.game.phase{Phase::Player=>{self.stage=format!("stand-{i}");self.tap(1)},Phase::Result=>return,_=>panic!("unexpected phase")}}panic!("settle timeout")}
}
fn ppm(path:PathBuf,p:&[u16],w:usize,h:usize){let mut f=std::io::BufWriter::new(File::create(path).unwrap());writeln!(f,"P6\n{w} {h}\n255").unwrap();for &c in p{f.write_all(&[(((c>>11)&31)*255/31)as u8,(((c>>5)&63)*255/63)as u8,((c&31)*255/31)as u8]).unwrap()}}
fn main(){std::thread::Builder::new().stack_size(16*1024*1024).spawn(||{
 let root=PathBuf::from(std::env::args().nth(1).expect("output dir"));fs::create_dir_all(&root).unwrap();
 for round in [false,true]{for fast in [false,true]{for (seed,kind) in [(10,"double"),(591,"aces"),(37,"twentyone"),(461,"resplit")]{for guide in [false,true]{
  let mut f=Flow::new(seed,round,fast,guide,&root,seed==10&&fast&&!guide);f.start();f.action("SPLIT");f.quiet();
  match kind{"double"=>{f.action("DOUBLE");f.quiet();f.action("DOUBLE");},"resplit"=>{f.action("SPLIT");f.quiet();f.action("SPLIT");},_=>{}}
  f.settle();f.stage="result-review".into();for _ in 0..f.a.game.hand_count{f.tap(2)}
 }}}}
}).unwrap().join().unwrap()}
