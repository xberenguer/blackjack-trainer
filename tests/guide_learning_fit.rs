use stardust_blackjack::{cards::{Card,Hand},engine::{Engine,Phase},guide,render::{guide_text_width,guide_text_height},rules::{Profile,Rules,MAX_HANDS}};
fn hand(ranks:&[u8])->Hand {let mut h=Hand::EMPTY;h.bet=500;for(i,&r) in ranks.iter().enumerate(){h.add(Card::from_id(r-2).unwrap(),i as u16);}h}
fn check(g:&Engine)->bool {
 let h=&g.hands[0];let width=if h.count()==2 {119}else{75};
 let Some(row)=guide::chart_row(h,g.dealer.cards()[0],g.legal_mask(),g.rules) else{return false};
 assert!(guide_text_width(row.context().as_str(),9)<=75,"hand context overflows");
 let (mut tips,_)=row.learning_lines(row.current_action(),width);
 let count=tips.iter().filter(|t|!t.as_str().is_empty()).count();
 if count<4 && let Some(note)=row.availability_note(h,g.rules){use core::fmt::Write;let _=write!(tips[count],"{note}");}
 let n=tips.iter().filter(|t|!t.as_str().is_empty()).count();assert!(n<=5);
 for (i,line) in tips.iter().enumerate() {
  let s=line.as_str();assert!(guide_text_width(s,9)<=width,"{s} needs{}; width{width},hand{:?},up{:?}",guide_text_width(s,9),h.cards(),g.dealer.cards()[0]);
  let y=if n>=5 {90+i*9}else if n==4 {96+i*10}else{99+i*12};assert!(y+guide_text_height(s,if n>=5 {9}else{10}) as usize<=135 || s.is_empty(),"vertical {s}");
 }
 true
}
#[test]
fn every_supported_two_and_three_card_strategy_tip_fits_without_tiny_fonts() {
 let mut checked=0;
 for p in Profile::ALL {for decks in [1,6,8] {
  let r=Rules::for_profile(p).with_decks(decks).unwrap();let mut g=Engine::new(1,r).unwrap();g.phase=Phase::Player;g.hand_count=1;
  for a in 2..=14 {for b in 2..=14 {for funded in [false,true] {for split in [false,true] {for full in [false,true] {
   let mut h=hand(&[a,b]);h.split=split;g.hands[0]=h;g.bankroll=if funded{100000}else{0};g.hand_count=if full {MAX_HANDS}else{1};
   for up in 2..=14 {g.dealer=hand(&[up,8]);checked+=usize::from(check(&g));}
  }}}}}
  g.bankroll=100000;g.hand_count=1;
  for a in 2..=14 {for b in 2..=14 {for c in 2..=14 {
   g.hands[0]=hand(&[a,b,c]);
   for up in 2..=14 {g.dealer=hand(&[up,8]);checked+=usize::from(check(&g));}
  }}}
 }}
 println!("Checked {checked} actual legal tips including J/Q/K upcards, all18rule/deck setups, funding, split/cap and three-card hands");
 assert!(checked>300000);
}

#[test]
fn six_has_an_open_upper_right_and_eight_has_two_closed_loops() {
 use stardust_blackjack::{canvas::Canvas,render::Renderer};
 let mut r=Renderer::default();let mut six=Canvas::default();let mut eight=Canvas::default();
 r.guide_text(&mut six,(0,0),"6",9,0xffff);r.guide_text(&mut eight,(0,0),"8",9,0xffff);
 for y in [1,2] {assert_eq!(six.pixels[y*240+4],0);assert_eq!(eight.pixels[y*240+4],0xffff);}
 for y in [1,2,4,5] {assert_eq!(eight.pixels[y*240+2],0);}
 assert_ne!(six.pixels,eight.pixels);
}

#[test]
fn every_counted_teaching_cell_calls_the_actual_policy_not_a_basic_strategy_row() {
 use stardust_blackjack::deviations::{self,Count};
 let mut cases=0;
 for p in Profile::ALL {for decks in [1,6,8] {
  let rules=Rules::for_profile(p).with_decks(decks).unwrap();
  let undealt=(decks as u16*52)/2;
  for a in 2..=14 {for b in 2..=14 {
   let h=hand(&[a,b]);let mut g=Engine::new(7,rules).unwrap();g.phase=Phase::Player;g.hand_count=1;g.hands[0]=h;g.bankroll=100000;
   for rc in [-18,-3,0,3,6,18] {
    let c=Count{running:rc,undealt,decks,observed:decks as u16*52-undealt,shoe:1};
    if !c.valid(rules){continue;}
    let Some((row,_))=guide::counted_chart_row(&h,Card::from_id(1).unwrap(),g.legal_mask(),rules,c)else{continue};
    for(i,&up)in guide::DEALER_VALUES.iter().enumerate(){
     let card=Card::from_id(if up==11{12}else{up-2}).unwrap();
     let expected=deviations::recommend(&h,card,g.legal_mask(),rules,c).play.unwrap().best;
     assert_eq!(row.actions[i],expected);cases+=1;
    }
   }
  }}
 }}
 assert!(cases>100000);println!("{cases} counted cells agree with the actual policy");
}
#[test]
fn high_count_tens_do_not_teach_stand_against_every_dealer() {
 use stardust_blackjack::{deviations::Count,engine::Action};
 let r=Rules::default();let mut g=Engine::new(7,r).unwrap();g.phase=Phase::Player;g.hand_count=1;g.hands[0]=hand(&[13,13]);g.bankroll=100000;
 let c=Count{running:18,undealt:156,decks:6,observed:156,shoe:1};
 let(row,_)=guide::counted_chart_row(&g.hands[0],Card::from_id(5).unwrap(),g.legal_mask(),r,c).unwrap();
 assert_eq!(row.current_action(),Action::Stand);
 assert_eq!(row.actions[2],Action::Split); // dealer4 atTC+6
 assert_eq!(row.actions[3],Action::Split); // dealer5
 assert_eq!(row.actions[4],Action::Split); // dealer6
 assert_ne!(row.action_mask(Action::Stand),0x3ff);
}
#[test]
fn counted_rule_text_also_fits_the_long_and_restricted_hands() {
 use stardust_blackjack::deviations::Count;
 let mut checked=0;
 for p in Profile::ALL {for decks in [1,6,8]{let r=Rules::for_profile(p).with_decks(decks).unwrap();
  for ranks in [&[10,2][..],&[10,3],&[10,5],&[10,6],&[10,10],&[14,7],&[14,8],&[2,4,6],&[2,5,6],&[2,6,8],&[14,2,5]] {
   let mut g=Engine::new(8,r).unwrap();g.phase=Phase::Player;g.hand_count=1;g.hands[0]=hand(ranks);g.bankroll=100000;
   for rc in [-18,-6,-3,0,3,6,18] {let c=Count{running:rc,undealt:decks as u16*26,decks,observed:decks as u16*26,shoe:1};if !c.valid(r){continue;}
    let Some((row,_))=guide::counted_chart_row(&g.hands[0],Card::from_id(1).unwrap(),g.legal_mask(),r,c)else{continue};
    let w=if ranks.len()==2{119}else{75};
    for action in guide::TEACHING_ACTIONS {if row.action_mask(action)==0{continue;}
     let(tips,_)=row.learning_lines(action,w);
     for t in tips {assert!(guide_text_width(t.as_str(),9)<=w,"counted text {} exceeds{} for{:?} /RC{}",t.as_str(),w,ranks,rc);}
     checked+=1;
    }
   }
  }
 }}
 println!("{checked} counted layouts fit");
}

#[test]
fn hard12_at_true1_stands4to6_and_at_true2_stands3to6() {
 use stardust_blackjack::{deviations::Count,engine::Action};
 let r=Rules::default();let mut g=Engine::new(7,r).unwrap();g.phase=Phase::Player;g.hand_count=1;g.hands[0]=hand(&[10,2]);g.bankroll=100000;
 for (rc,expected) in [(3,0b0000011100u16),(6,0b0000011110u16)] {
  let c=Count{running:rc,undealt:156,decks:6,observed:156,shoe:1};
  let(row,_)=guide::counted_chart_row(&g.hands[0],Card::from_id(1).unwrap(),g.legal_mask(),r,c).unwrap();
  assert_eq!(row.action_mask(Action::Stand),expected);
  assert_eq!(row.action_mask(Action::Hit),0x3ff^expected);
 }
}

#[test]
fn specific_conditions_stay_first_and_current_fallback_is_still_yellow() {
 use stardust_blackjack::{deviations::Count,engine::Action};
 let r=Rules::default();let mut g=Engine::new(7,r).unwrap();g.phase=Phase::Player;g.hand_count=1;g.hands[0]=hand(&[10,2]);g.bankroll=100000;
 for(rc,range,chosen,mask)in[(3,"STAND vs 4-6",Action::Hit,2u8),(6,"vs 3-6",Action::Stand,1u8)]{
  let c=Count{running:rc,undealt:156,decks:6,observed:156,shoe:1};
  let(row,_)=guide::counted_chart_row(&g.hands[0],Card::from_id(1).unwrap(),g.legal_mask(),r,c).unwrap();
  let(lines,active)=row.learning_lines(chosen,119);
  assert_eq!(lines[0].as_str(),range);assert_eq!(lines[1].as_str(),"HIT all others");assert_eq!(active,mask);
 }
}
