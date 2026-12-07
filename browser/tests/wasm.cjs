// Real compiled Rust ABI: no C++ oracle and no JavaScript implementation of rules.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {createHash} = require('node:crypto');
const pairedGolden = require('./paired-golden.json');
const root = path.resolve(__dirname, '..');
const core=fs.existsSync(path.join(root,'../src/lib.rs'))?path.resolve(root,'..'):path.resolve(root,'../../rust-v010-proto');
const moduleBytes = fs.readFileSync(path.join(root, 'stardust-rust.wasm'));
(async () => {
  const module = await WebAssembly.compile(moduleBytes);
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'standalone Rust has no runtime imports');
  const { exports: w } = await WebAssembly.instantiate(module, {});
  const expectedVersion = fs.readFileSync(path.join(core, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m)[1];
  const actualVersion = new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.sb_version(), w.sb_version_len()));
  assert.equal(actualVersion, expectedVersion, 'compiled browser version must match the current game source');
  const SIZE=w.sb_save_size();
  let clock = 0;
  const view = () => new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.sb_view(), w.sb_view_len()));
  const item = () => new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.sb_menu_item(), w.sb_menu_item_len()));
  const tick = (ms = 50) => { clock += ms; w.sb_tick(clock); };
  const buttons = (mask, advance = 1) => { clock += advance; w.sb_buttons(mask, clock); };
  const tap = (mask = 1) => { buttons(mask); buttons(0); };
  const hold = mask => { buttons(mask); buttons(mask, 850); buttons(0); };
  const focus = n => { let tries = 0; while (w.sb_focus() !== n) { assert(++tries < 50); tap(2); } };
  const select = label => {
    for (let attempts = 0; !item().toLowerCase().includes(label.toLowerCase()); attempts++) {
      assert(attempts < 50, `missing ${label}: ${view()} / ${item()}`);
      tap(2);
    }
    tap();
  };
  const boot = (seed = 2) => { clock = 0; w.sb_boot(seed, 0); };
  const save = () => { const size=w.sb_save_size(); assert.equal(size,SIZE); assert.equal(w.sb_save_export(),size); return Buffer.from(new Uint8Array(w.memory.buffer,w.sb_save_buffer(),size)); };
  const load = bytes => { new Uint8Array(w.memory.buffer).set(bytes, w.sb_save_buffer()); return w.sb_save_import(bytes.length); };
  const capture = () => {
    w.sb_render();
    return Buffer.from(new Uint8Array(w.memory.buffer, w.sb_frame(), w.sb_frame_len() * 2)).toString('base64');
  };
  const uniquePages = (count, button, portrait = 0) => {
    const first = capture();
    const pages = new Set();
    for (let page = 0; page < count; page++) {
      assert.equal(w.sb_frame_is_portrait(), portrait);
      pages.add(capture());
      tap(button);
    }
    assert.equal(pages.size, count);
    assert.equal(capture(), first, 'the final tap returns to the first page');
  };
  boot();
  assert.equal(w.memory.buffer.byteLength, 16 * 1024 * 1024);
  assert.equal(w.sb_frame_len(), 240 * 135);
  assert.equal(w.sb_frame_is_portrait(), 0);
  assert.equal(view(), 'Cut');
  assert.equal(w.sb_bankroll(), 100000n);
  assert.equal(w.sb_wager(), 500n);
  w.sb_render();
  const initialFrame = Buffer.from(new Uint8Array(w.memory.buffer, w.sb_frame(), 64800));
  assert(new Set(new Uint16Array(w.memory.buffer, w.sb_frame(), 32400)).size > 20);
  assert.throws(() => w.memory.grow(1), /Maximum memory size|Unable to grow/);
  // Chords consume both release tails, including long staggered releases.
  buttons(3); buttons(1, 1000); buttons(0); assert.equal(view(), 'Cut');
  // Cancellation never produces a tap or a hold.
  buttons(1); w.sb_cancel_buttons(); buttons(0, 1000); assert.equal(view(), 'Cut');
  buttons(2); buttons(2, 849); assert.equal(view(), 'Cut');
  buttons(2, 1); assert.equal(view(), 'Menu'); buttons(0); assert.equal(w.sb_focus(), 0);
  tap(); assert.equal(view(), 'Cut');
  for (let mode = 1; mode <= 4; mode++) { hold(1); assert.equal(w.sb_mode(), mode % 4); assert.equal(view(), 'Cut'); }
  // Release-time recognition works even with no intermediate held sample.
  for (const duration of [849, 850, 851, 5000]) {
    boot(); buttons(1); buttons(0, duration);
    assert.equal(w.sb_mode(), 0);
    assert.equal(view(), duration >= 850 ? 'OpeningDecks' : 'Burn');
  }
  boot();
  hold(1); assert.equal(view(),'OpeningDecks'); tap(2); tap(2); tap();
  assert.equal(view(),'Cut'); const oneDeck=save(); assert.equal(oneDeck[334],1);
  boot(); assert.equal(load(oneDeck),1); assert.equal(save()[334],1);
  tap(); hold(2); select('Charts & guide'); assert.equal(item(),'Strategy charts'); tap();
  assert.equal(view(),'FullStrategyChart');
  uniquePages(15, 1, 1);
  const overview = capture();
  hold(1); assert.equal(view(),'FullStrategyChart'); uniquePages(9, 1);
  hold(1); assert.equal(w.sb_frame_is_portrait(), 1); assert.equal(capture(), overview);
  hold(2); assert.equal(view(),'Burn'); assert.equal(w.sb_frame_is_portrait(), 0);
  boot();
  // Count question: all game/menu and chord decisions are inside Rust.
  hold(2); select('Training'); select('Practice'); select('Count'); assert.equal(view(), 'CountPractice');
  tap(); assert.equal(view(), 'CountAnswer');
  buttons(3); assert.equal(view(), 'CountResult');
  buttons(1, 1000); buttons(0); assert.equal(view(), 'CountResult');
  assert.equal(save().readBigUInt64LE(204), 1n);
  // Audio bank ABI is bounded and sample-identical to its bundled Rust asset.
  for (let cue = 1; cue <= 14; cue++) {
    assert.equal(w.sb_audio_rate(cue), 22050);
    assert(w.sb_audio_samples(cue) > 0);
    assert(w.sb_audio_data(cue) > 0);
    assert.equal(w.sb_audio_interruptible(cue), Number(cue === 6 || cue === 7));
  }
  for (const cue of [0, 15, 0xffffffff]) {
    assert.equal(w.sb_audio_samples(cue), 0); assert.equal(w.sb_audio_data(cue), 0);
  }
  // Every published save version migrates, retaining exact >2^53 counters.
  for (let version = 1; version <= 8; version++) {
    const fixture = fs.readFileSync(path.join(core, 'tests/data', `save-v${version}.bin`));
    boot(); assert.equal(load(fixture), 1); assert.equal(w.sb_mode(), 0, 'boot is always Off');
    const output = save();
    const oldAt = version < 3 ? 16 : 24;
    assert.deepEqual(output.subarray(24, 200), fixture.subarray(oldAt, oldAt + 176));
    if (version >= 5) assert.deepEqual(output.subarray(204, 332), fixture.subarray(204, 332));
    if (version >= 6) assert.deepEqual(output.subarray(200,202),fixture.subarray(200,202)); assert.equal(output[202],20); assert.equal(output[203],15);
    if (version >= 7) assert.deepEqual(output.subarray(332,580),fixture.subarray(332,580));
    if(version===8)assert.deepEqual(output.subarray(580,2632),fixture.subarray(580,2632));
    assert.equal(load(fixture), 0, 'load cannot overwrite a live app repeatedly');
    const corrupt = Buffer.from(fixture); corrupt[20] ^= 1;
    boot(); assert.equal(load(corrupt), 0);
    assert.equal(w.sb_bankroll(), 100000n);
  }
  boot();
  for (const length of [0, 1, 195, 197, 207, 209, 335, 337, 583, 585, SIZE-1,SIZE+1,0xffffffff]) assert.equal(w.sb_save_import(length), 0);
  // An actual Rust wager prompt records the legal wrong first bet unchanged.
  boot(); tap(); assert.equal(view(),'Burn');
  hold(2); select('Training'); select('Practice'); select('Bet'); assert.equal(view(),'WagerPractice');
  focus(1); tap(); assert.equal(view(),'WagerAnswer');
  tap(); focus(4); tap(); assert.equal(view(),'WagerResult');
  assert.equal(w.sb_wager(),500n);
  assert.equal(save().readBigUInt64LE(356),1n);
  assert.equal(save().readBigUInt64LE(372),1n);
  tap(); assert.equal(w.sb_wager(),1000n,'play keeps the chosen wrong legal wager');
  // Multi-seat preferences exercise the actual WASM controller and reveal/tick path.
  const crc32 = bytes => { let c=0xffffffff; for(const b of bytes) {c^=b;for(let i=0;i<8;i++)c=(c>>>1)^((c&1)?0xedb88320:0);} return(c^0xffffffff)>>>0; };
  // The new hierarchy is discoverable by labels, not by incidental row IDs.
  const home = () => {
    for (let attempts=0;view()!=='Menu';attempts++) {
      assert(attempts<12, `cannot reach root from ${view()}`);hold(2);
    }
  };
  const charts = () => {home();select('Charts & guide');};
  const returnToGame = expected => {const before=[w.sb_rounds(),w.sb_bankroll(),w.sb_wager(),w.sb_phase()];hold(2);assert.equal(view(),expected);assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager(),w.sb_phase()],before,'global return preserves live game');};
  const rows = () => {
    const first=w.sb_focus(),items=[];
    do {assert(items.length<24, `menu does not cycle in ${view()}`);items.push(item());tap(2);}while(w.sb_focus()!==first);
    return items;
  };
  const rootRows=['Back to game','Bet','Training','Charts & guide','Table','Session','Settings'];
  boot();home();assert.deepEqual(rows(),rootRows);
  for(let attempts=0;item()!=='Settings';attempts++){assert(attempts<rootRows.length);tap(2);}
  const wrapFocus=w.sb_focus();capture();assert.equal(w.sb_focus(),wrapFocus,'painting a faded next-item preview never changes selection');
  tap(2);assert.equal(item(),'Back to game','the wrap preview is a hint, not an extra selectable row');
  select('Training');assert.deepEqual(rows(),['Mode','Strategy','Live counts','Practice','Progress','Advice & EV','Back']);
  select('Live counts');assert.deepEqual(rows(),['Normal play','Guide mode','Count info','Back']);select('Count info');assert.equal(view(),'CountInfo');tap();assert.equal(view(),'LiveCounts');select('Back');
  select('Practice');assert.deepEqual(rows(),['Counting','Bet sizing','Deviations','Back']);select('Back');
  select('Progress');assert.deepEqual(rows(),['Hand play','Counting','Bet sizing','Deviations','Reset training stats','Back']);select('Hand play');assert.deepEqual(rows(),['Accuracy','History','Back']);
  home();select('Charts & guide');assert.deepEqual(rows(),['Strategy charts','Read a chart','Counting guide','Betting guide','Count deviations','Expected results','Controls','Training modes','Back']);
  select('Read a chart');assert.equal(view(),'ChartGuide');uniquePages(8, 2);
  tap();assert.equal(view(),'FullStrategyChart');assert.equal(w.sb_frame_is_portrait(),1);returnToGame('Cut');charts();
  select('Counting guide');assert.equal(view(),'CountReference');uniquePages(3, 1);returnToGame('Cut');charts();
  select('Betting guide');assert.equal(view(),'CountReference');uniquePages(3, 1);returnToGame('Cut');charts();
  select('Count deviations');assert.equal(view(),'CountReference');uniquePages(9, 1);returnToGame('Cut');charts();
  home();select('Settings');assert.deepEqual(rows(),['Display','Sound','Speed','Save/resume','Back']);
  select('Sound');assert.deepEqual(rows(),['Master sound','Volume','Categories','Test sounds','Back']);select('Categories');assert.deepEqual(rows(),['Menus','Cards','Results','Back']);select('Back');select('Test sounds');assert.deepEqual(rows(),['Deal','Win','Menu','Back']);
  home();select('Table');assert.deepEqual(rows(),['Table setup','Current rules','Shoe info','Review cards','Back']);select('Current rules');assert.equal(view(),'Rules');tap();assert.equal(view(),'TableMenu');
  home();select('Session');assert.equal(view(),'SessionMenu');assert.deepEqual(rows(),['Overview','Reports','Bankroll','New session','Back']);
  select('Reports');assert.equal(view(),'AnalysisMenu');
  assert.deepEqual(rows(),['Session statistics','Net history','Round records','Decision accuracy','Decision EV','Decision history','About these reports','Back']);
  select('Net history');assert.equal(view(),'AnalysisGraph');tap();assert.equal(view(),'AnalysisMenu');
  home();select('Charts & guide');select('Expected results');assert.equal(view(),'LongRunEv');
  const reportTable = [w.sb_rounds(), w.sb_bankroll(), w.sb_wager()];
  // The footer names the remembered task; compare the chart separately when
  // deliberate setup/menu navigation changes that footer.
  const graph = () => { w.sb_render(); return Buffer.from(new Uint8Array(w.memory.buffer,w.sb_frame(),240*120*2)).toString('base64'); };
  const digest = base64 => createHash('sha256').update(Buffer.from(base64,'base64')).digest('hex');
  const actions = () => {const before=[w.sb_rounds(),w.sb_bankroll(),w.sb_wager(),w.sb_phase()];hold(1);if(!rows().includes('Understand results')){charts();select('Expected results');hold(1);}assert(rows().includes('Understand results'));assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager(),w.sb_phase()],before,'task-menu navigation preserves the live table');};
  const suggestedRows=['100 rounds / $1,000','1,000 rounds / $1,000','10,000 rounds / $1,000','Compare $1k / $10k','Edit your simulation','Useful info','All setups','Back'];
  assert.deepEqual([pairedGolden.opening.scenario,pairedGolden.opening.horizon_index,pairedGolden.opening.start_cents,pairedGolden.opening.rounds,pairedGolden.opening.sessions],
    [3,0,100000,100,10000],'fresh Expected results is the real100-round/$1k/10k-session study');
  const openingFrame=capture();
  assert.equal(digest(openingFrame),pairedGolden.opening.frame_sha256,'fresh100-round graph matches native pixels');
  assert.equal(w.sb_simulation_presentation_active(),0);
  for(let index=0;index<4;index++){
    assert.equal(digest(graph()),pairedGolden.short[index].graph_sha256,'Grey cycles three100-round plans and the fixed1000-round next length');
    assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager()],reportTable);
    tap(2);
  }
  assert.equal(capture(),openingFrame,'fourGrey taps return to the exact100-round opening');
  tap();assert.deepEqual(rows(),suggestedRows);
  assert.equal(digest(capture()),pairedGolden.suggested_sha256,'Blue opens the native Suggested Setups menu');
  select('Back');assert.equal(capture(),openingFrame,'Back restores the precise raw graph, including its menu bookmark');
  tap();select('Useful info');select('Bankroll & risk');
  assert.equal(w.sb_simulation_presentation_active(),1);
  for(let page=0;page<6;page++){
    const frame=capture();
    assert.equal(digest(frame),pairedGolden.story[page].frame_sha256,`explicit presentation page${page} matches native real-data pixels`);
    tap();assert.deepEqual(rows(),suggestedRows);assert.equal(w.sb_simulation_presentation_active(),0);
    select('Edit your simulation');select('Back');assert.deepEqual(rows(),suggestedRows);
    select('Back');assert.equal(capture(),frame,'nested setupBack restores this exact presentation page');
    assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager()],reportTable);
    tap(2);
  }
  assert.equal(digest(capture()),pairedGolden.story[0].frame_sha256,'sixGrey taps wrap all presentation pages');
  tap();select('Useful info');assert.equal(item(),'Bankroll & risk');assert.equal(w.sb_simulation_presentation_active(),0);
  assert.equal(digest(capture()),pairedGolden.story_topics_sha256,'Useful info opens native Topics');
  select('Bankroll & risk');hold(1);assert.equal(item(),'Understand results');
  select('Back to graph');assert.equal(capture(),openingFrame,'the explicit story preserves its underlying100-round report');
  const pairedOrder=[[1000000,100000],[100000,100000],[1000000,10000],[100000,10000]];
  const pairedFixtures=pairedOrder.map(([start,rounds])=>{
    const found=pairedGolden.paired.filter(p=>p.start_cents===start&&p.rounds===rounds);assert.equal(found.length,1);return found[0];
  });
  // Deliberately restore10k before the older catalog/inspection fixtures.
  tap();select('10,000 rounds / $1,000');
  actions();select('Compare & simulate');select('Hi-Lo, counted bets');
  const recordedData=graph();
  tap(2);const browsedBasic=graph();assert.notEqual(browsedBasic,recordedData);
  tap(2);const browsedFlat=graph();assert.notEqual(browsedFlat,browsedBasic);
  tap(2);assert.equal(graph(),recordedData,'10k preset caps the next length and cycles three unique plans');
  tap();assert.deepEqual(rows(),suggestedRows);select('Back');assert.equal(graph(),recordedData,'BlueSetup never changes the displayed cohort');
  actions();assert.equal(view(),'LongRunEvSetup');
  assert.deepEqual(rows(),['Understand results','Compare & simulate','Explore graph','Back to graph']);
  select('Understand results');assert.equal(view(),'LongRunEvDetails');uniquePages(6,2);
  tap();assert.deepEqual(rows(),['Bankroll & risk','Results','Why the lines move','Read the graph','Setup & samples','Model limits','Back to graph']);
  select('Bankroll & risk');assert.equal(view(),'LongRunEvDetails');uniquePages(6,2);
  assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager()],reportTable,'the six-page presentation never changes the live table');
  tap();assert.deepEqual(rows(),suggestedRows);select('Back');assert.equal(digest(capture()),pairedGolden.story[0].frame_sha256,'BlueSetup/Back preserves the presentation page');
  tap();select('Useful info');assert.equal(item(),'Bankroll & risk','Useful info returns from Suggested Setups to Topics');
  select('Bankroll & risk');tap();select('Useful info');assert.equal(item(),'Bankroll & risk','The visible setup route returns to Topics');
  select('Bankroll & risk');hold(1);assert.equal(item(),'Understand results','Hold Blue keeps the existing four-task shortcut');
  select('Back to graph');hold(1); // Leave the Suggested-origin lesson before testing ordinary task navigation.
  select('Understand results');tap();
  select('Read the graph');assert.equal(view(),'LongRunEvDetails');uniquePages(6,2);tap();select('Back to graph');
  assert.equal(graph(),recordedData,'lesson pages and holds preserve the exact recorded graph and cohort');
  hold(1);select('Explore graph');
  assert.deepEqual(rows(),['Inspect graph','Zoom in','Zoom out','Reset graph','Go to round','Scale & bands','Round details','Back to graph']);
  select('Inspect graph');assert.equal(view(),'LongRunEv');const pointData=graph();
  tap(1);const previousPoint=graph();assert.notEqual(previousPoint,pointData,'explicit inspection selects the previous real checkpoint');
  tap(2);assert.equal(graph(),pointData,'inspection returns to the same real endpoint without switching cohorts');
  hold(1);select('Zoom in');assert.equal(view(),'LongRunEv');const firstZoom=graph();assert.notEqual(firstZoom,pointData);
  hold(1);assert.equal(item(),'Zoom in','the graph reopens the same Explore action');
  tap();assert.equal(view(),'LongRunEv');assert.notEqual(graph(),firstZoom,'hold plus tap repeats zoom without a menu maze');
  hold(1);select('Zoom out');assert.equal(graph(),firstZoom);
  hold(1);assert.equal(item(),'Zoom out');tap();assert.equal(graph(),pointData,'zoom restores the exact original data window and cohort');
  tap(1);assert.equal(graph(),previousPoint);
  hold(1);select('Browse graphs');assert.equal(graph(),recordedData,'leaving inspection presents the full graph and actual endpoint');
  hold(1);select('Inspect graph');assert.equal(graph(),previousPoint,'re-entering inspection preserves its exact checkpoint');
  tap(2);assert.equal(graph(),pointData);
  hold(1);select('Round details');assert.equal(view(),'LongRunEvDetails');uniquePages(2,2);tap();
  select('Back to graph');
  hold(1);select('Scale & bands');
  assert.deepEqual(rows(),['Fit all outcomes','Focus average / median','Outcome bands','Lower balance','Upper balance','Apply balance range','Keep scale across plans','Back']);
  select('Lower balance');assert.equal(view(),'LongRunEvDetails');assert.equal(item(),'Digit');
  select('Cancel');select('Back');
  actions();assert.equal(item(),'Understand results','explicit reopening returns to the four tasks');
  select('Compare & simulate');
  assert.deepEqual(rows(),['Basic, fixed bet','Hi-Lo, fixed bet','Hi-Lo, counted bets','Bankroll $1k vs $10k','Table & length','Your simulation','Back to graph']);
  select('Bankroll $1k vs $10k');assert.equal(view(),'LongRunEv');
  const pairedGraphs=[];
  assert.deepEqual(pairedFixtures.map(p=>[p.start_cents,p.rounds,p.sessions,p.stopped,p.raw_mean_cents,p.raw_median_cents,p.display_mean_change_cents,p.display_median_change_cents]),[
    [1000000,100000,1000,7,1745503,1735500,745503,735500],
    [100000,100000,1000,620,419533,250,319533,-99750],
    [1000000,10000,1000,0,1075129,1078375,75129,78375],
    [100000,10000,1000,447,152234,105250,52234,5250],
  ],'native fixture preserves raw ending balances and explicitly subtracts each starting balance for gain/loss');
  const number = (current,wanted,digits) => {
    const from=String(current).padStart(digits,'0'),to=String(wanted).padStart(digits,'0');
    assert.equal(from.length,digits);assert.equal(to.length,digits);
    for(let d=0;d<digits;d++){
      assert.equal(item(),'Digit');
      for(let n=0;n<(Number(to[d])-Number(from[d])+10)%10;n++)tap();
      tap(2);
    }
    assert.equal(item(),'Save');tap();
  };
  for(let page=0;page<4;page++){
    if(page===2){tap();select('Compare $1k / $10k');}
    pairedGraphs.push(graph());
    assert.equal(digest(graph()),pairedFixtures[page].graph_sha256,'WASM gain/loss graph matches the native raw-balance adapter in the intended story order');
    assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager()],reportTable,'paired examples preserve the live table');
    actions();select('Understand results');
    assert.equal(digest(capture()),pairedFixtures[page].summary_sha256,'Summary reports ending balances, not gain/loss');
    hold(1);select('Explore graph');select('Round details');
    assert.equal(digest(capture()),pairedFixtures[page].point_sha256,'POINT explicitly labels average and median ending balances');
    tap();select('Browse graphs');
    tap(2);
  }
  assert.equal(new Set(pairedGraphs).size,4,'four real paired pages distinguish both starting bankrolls and horizons');
  assert.equal(graph(),pairedGraphs[2],'Grey toggles the short pair without silently changing its horizon');
  tap();assert.deepEqual(rows(),suggestedRows);select('Back');assert.equal(graph(),pairedGraphs[2]);
  // Choose the small10k partner with NEXT, then inspect its exact signed scale.
  tap(2);assert.equal(graph(),pairedGraphs[3]);
  actions();select('Explore graph');select('Scale & bands');
  assert.deepEqual(rows(),['Fit all outcomes','Focus average / median','Outcome bands','Maximum loss ($)','Maximum gain ($)','Apply gain/loss range','Keep scale across plans','Back']);
  select('Maximum loss ($)');
  assert.equal(digest(capture()),pairedGolden.range['loss-editor_sha256'],'loss editor shows a positive magnitude below zero');
  number(pairedGolden.range.loss_default,2000,pairedGolden.range.digits);
  select('Maximum gain ($)');
  assert.equal(digest(capture()),pairedGolden.range['gain-editor_sha256'],'gain editor names the amount above zero');
  number(pairedGolden.range.gain_default,4000,pairedGolden.range.digits);
  select('Keep scale across plans');
  assert.equal(digest(graph()),pairedGolden.range['paired-locked_sha256'],'positive loss magnitude applies a negative $2000 bound and positive $4000 gain');
  hold(1);assert(rows().includes('Browse graphs'));select('Browse graphs');tap(2);
  assert.equal(digest(graph()),pairedGolden.range['paired-locked-next_sha256'],'a locked gain/loss scale survives a starting-bankroll comparison');
  actions();select('Compare & simulate');select('Hi-Lo, counted bets');
  assert.equal(digest(graph()),pairedGolden.range['normal-auto-after-pair_sha256'],'switching to balance restores auto scale rather than reusing gain/loss bounds');
  actions();select('Compare & simulate');select('Bankroll $1k vs $10k');
  assert.equal(graph(),pairedGraphs[0],'switching back to gain/loss also clears the old balance-domain scale');
  hold(1);assert.equal(item(),'Bankroll $1k vs $10k');assert.equal(w.sb_focus(),3,'the paired comparison retains its semantic row');
  select('Hi-Lo, counted bets');assert.equal(graph(),recordedData,'paired examples do not replace the regular recorded comparison setup');
  hold(1);
  select('Basic, fixed bet');assert.equal(view(),'LongRunEv');const basicData=graph();assert.equal(basicData,browsedBasic,'the menu and fast carousel use the same real recorded study');
  hold(1);assert.equal(item(),'Basic, fixed bet');tap(2);assert.equal(item(),'Hi-Lo, fixed bet');tap();
  assert.equal(view(),'LongRunEv');assert.notEqual(graph(),basicData,'the next plan opens its own recorded outcomes immediately');
  hold(1);assert.equal(item(),'Hi-Lo, fixed bet');tap(2);assert.equal(item(),'Hi-Lo, counted bets');tap();
  assert.equal(graph(),recordedData,'three-plan comparison retains the selected table, length and original counted-bet cohort');
  hold(1);select('Your simulation');assert.deepEqual(rows(),['Run simulation','Session','Betting','Table','Sampling','Back']);
  select('Table');select('Decks');select('Rules preset');select('Back');select('Back');
  select('Back to graph');assert.equal(view(),'LongRunEv');
  assert.equal(graph(),recordedData,'editing the next run never changes the displayed recorded cohort');
  assert.deepEqual([w.sb_rounds(), w.sb_bankroll(), w.sb_wager()],reportTable);
  returnToGame('Cut');charts();select('Expected results');assert.equal(graph(),recordedData,'reopening a selected legacy study preserves its cohort instead of reapplying the fresh default');
  hold(1);assert.deepEqual(rows(),['Understand results','Compare & simulate','Explore graph','Back to graph']);
  assert.equal(item(),'Understand results','leaving and reopening clears the remembered task');
  select('Back to graph');returnToGame('Cut');charts();
  select('Controls');assert.equal(view(),'Controls');uniquePages(6, 2);tap();assert.equal(view(),'Reference');
  select('Training modes');assert.equal(view(),'TrainingModes');uniquePages(4, 2);tap();assert.equal(view(),'Reference');
  home();select('Back to game');assert.equal(view(),'Cut');
  // Generic high-limit examples are pending settings, then apply through the
  // same table controller. They are not a new strategy family or casino claim.
  boot(7);tap();home();select('Table');select('Table setup');tap();
  assert.equal(view(),'ProfilePreset');const beforeHighLimit=save(),beforeHighBank=w.sb_bankroll();
  focus(6);tap();assert.equal(view(),'TableProfile');
  assert.deepEqual(save(),beforeHighLimit,'choosing the example changes pending settings only');
  assert.equal(w.sb_bankroll(),beforeHighBank,'a table example never adds money automatically');
  focus(6);tap();assert.equal(view(),'Cut');
  const highLimitPrefs=save();assert.equal(highLimitPrefs[11],1);assert.equal(highLimitPrefs[334],0,'S17 uses its original six-deck default without an override');
  assert.equal(highLimitPrefs.readUInt32LE(16),10000);assert.equal(highLimitPrefs.readUInt32LE(20),1000000);
  home();select('Session');select('Bankroll');
  assert.deepEqual(rows(),['Balance details','Add $1000','Add $10,000','Add $100,000','Back']);
  const beforeFunding=w.sb_bankroll();select('Add $10,000');select('Add $100,000');
  assert.equal(w.sb_bankroll(),beforeFunding+11000000n,'larger buy-ins add exactly the selected virtual chips');
  assert.equal(w.sb_rounds(),0,'funding does not play or settle a hand');
  focus(2);assert.equal(item(),'Back','legacy Bankroll Back keeps semantic ID2');tap();assert.equal(view(),'SessionMenu');
  for(const [index,amount]of [10000n,20000n,50000n,200000n].entries()){
    home();select('Bet');focus(index);tap();assert.equal(w.sb_wager(),amount,'quick wagers scale with the actual table minimum');
  }
  home();select('Bet');focus(0);tap();home();select('Bet');focus(4);tap();assert.equal(view(),'Amount');
  focus(2);tap();focus(4);tap();assert.equal(w.sb_wager(),60000n,'custom large step is five $100 minimum units');
  // Real confirmation actions have distinct bankroll/score scopes. Supply only
  // valid synthetic lifetime counters, keeping the fresh table/preferences.
  const ranges=[[24,200],[204,332],[356,580],[584,2632]];
  const counterBytes=b=>ranges.map(([start,end])=>Buffer.from(b.subarray(start,end)));
  boot();const populated=save(),history=fs.readFileSync(path.join(core,'tests/data/save-v8.bin'));
  for(const [start,end]of ranges)history.copy(populated,start,start,end);
  populated[202]=37;populated[10]=(populated[10]&7)|(3<<3)|(2<<5);populated.writeUInt32LE(crc32(populated.subarray(0,-4)),populated.length-4);
  assert.equal(load(populated),1);assert(save().readBigUInt64LE(24)>0n);
  tap();tap();for(let i=0;i<30;i++)tick(50);
  const live={phase:w.sb_phase(),rounds:w.sb_rounds(),chips:w.sb_bankroll(),wager:w.sb_wager()};
  home();assert.deepEqual(rows().slice(-rootRows.length),rootRows,'legal hand actions precede the same menu rows');select('Session');
  const activeSave=save();select('New session');assert.equal(view(),'Notice','cannot abandon a paid hand via new session');tap();assert.equal(view(),'SessionMenu');assert.deepEqual(save(),activeSave);
  assert.deepEqual({phase:w.sb_phase(),rounds:w.sb_rounds(),chips:w.sb_bankroll(),wager:w.sb_wager()},live);
  home();select('Training');select('Progress');select('Reset training stats');assert.equal(view(),'Notice','cannot erase training midway through a paid hand');tap();assert.equal(view(),'ProgressMenu');assert.deepEqual(save(),activeSave);
  home();select('Back to game');
  for(let guard=0;w.sb_phase()!==5;guard++){assert(guard<100,'round must settle before destructive actions');if(view()==='Table'&&[2,3].includes(w.sb_phase()))tap();tick(750);}
  tick(750);home();select('Session');
  const beforeCancel=save();select('New session');assert.equal(view(),'NewSessionConfirm');assert.equal(item(),'Cancel');tap();assert.equal(view(),'SessionMenu');assert.deepEqual(save(),beforeCancel);
  home();select('Training');select('Progress');select('Reset training stats');assert.equal(view(),'ResetStatsConfirm');assert.equal(item(),'Cancel');tap();assert.equal(view(),'ProgressMenu');assert.deepEqual(save(),beforeCancel);
  home();select('Session');select('New session');tap(2);assert.equal(item(),'Start new session');tap();assert.equal(view(),'Cut');assert.equal(w.sb_bankroll(),100000n);assert.equal(w.sb_wager(),BigInt(beforeCancel.readUInt32LE(16)));assert.deepEqual(counterBytes(save()),counterBytes(beforeCancel));assert.deepEqual(save().subarray(9,24),beforeCancel.subarray(9,24),'new session retains table and display preferences');assert.equal(save()[202],37,'new session retains sound preference');
  const beforeReset={phase:w.sb_phase(),rounds:w.sb_rounds(),chips:w.sb_bankroll(),wager:w.sb_wager()},prefs=Buffer.from(save().subarray(9,24));
  home();select('Training');select('Progress');select('Reset training stats');tap(2);assert.equal(item(),'Clear training stats');tap();
  assert.deepEqual({phase:w.sb_phase(),rounds:w.sb_rounds(),chips:w.sb_bankroll(),wager:w.sb_wager()},beforeReset,'reset scores leaves the current table intact');
  assert(counterBytes(save()).every(b=>b.every(v=>v===0)));assert.deepEqual(save().subarray(9,24),prefs);assert.equal(save()[202],37);
  const cleared=save();boot();assert.equal(load(cleared),1);assert(counterBytes(save()).every(b=>b.every(v=>v===0)),'cleared scores survive public reload');
  let seatedRounds=0;
  for(const [profile,seat] of [[0,0],[1,3],[2,6]]) {
    boot(21+seat);
    const fixture=Buffer.from(fs.readFileSync(path.join(core,'tests/data/save-v7.bin')));
    fixture[332]=0;fixture[11]=profile;fixture[12]=90;fixture[200]=6;fixture[201]=seat;
    fixture.writeUInt32LE(crc32(fixture.subarray(0,580)),580);
    assert.equal(load(fixture),1);
    let guard=0;
    while(w.sb_rounds()<20) {
      assert(++guard<20000,`seated ${profile}/${seat}: ${view()} phase ${w.sb_phase()}`);
      if(view()==='Cut'||view()==='Burn'||view()==='Refill'||view()==='Notice')tap();
      else if(view()==='Table'&&[1,2,3,5].includes(w.sb_phase()))tap();
      tick(750);w.sb_render();while(w.sb_sound()){}
    }
    seatedRounds+=w.sb_rounds();
    assert.equal(save()[200],6);assert.equal(save()[201],seat);
  }
  // Two identical custom jobs differ only by time spent inside the fixed-data
  // presentation. Their resumed progress and graph must match exactly.
  const customStoryProbe = extraTicks => {
    boot(331);tap();home();select('Charts & guide');select('Expected results');
    const live=[w.sb_rounds(),w.sb_bankroll(),w.sb_wager()];
    actions();select('Compare & simulate');select('Your simulation');select('Session');select('Rounds');
    number(1000,100000000,9);select('Back');select('Run simulation');
    hold(1);select('View graph');
    actions();select('Understand results');tap();select('Bankroll & risk');
    assert.equal(w.sb_simulation_presentation_active(),1);
    for(let page=0;page<6;page++){
      for(let i=0;i<extraTicks;i++)tick(1000);
      const storyFrame=capture();
      assert.equal(digest(storyFrame),pairedGolden.story[page].frame_sha256,'custom-run presentation uses the original fixed cohorts');
      tap();assert.deepEqual(rows(),suggestedRows);
      for(let i=0;i<extraTicks;i++)tick(1000);
      select('Edit your simulation');
      for(let i=0;i<extraTicks;i++)tick(1000);
      select('Back');
      if(page===3){
        select('1,000 rounds / $1,000');assert.equal(item(),'Keep current run');
        for(let i=0;i<extraTicks;i++)tick(1000);
        tap();assert.deepEqual(rows(),suggestedRows,'cancelling replacement returns to Suggested Setups');
      }
      select('Back');assert.equal(capture(),storyFrame,'setupBack preserves this real story graph and page');
      tap(2);
    }
    hold(1);select('Back to graph');assert.equal(w.sb_simulation_presentation_active(),0);
    const customGraph=graph();
    actions();select('Compare & simulate');select('Current run');
    const progress=capture();
    for(let i=0;i<5;i++)tick(1000);
    assert.notEqual(capture(),progress,'custom dealing resumes after leaving the presentation');
    assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager()],live,'presentation and custom work preserve the live table');
    return {customGraph,progress};
  };
  assert.deepEqual(customStoryProbe(0),customStoryProbe(20),'380 extra browser ticks in story/setup/nested menus/replacement cannot advance or replace the custom job');
  // A long custom run remains protected from the instant recorded examples.
  boot(331);tap();home();select('Charts & guide');select('Expected results');
  const beforeCustom=[w.sb_rounds(),w.sb_bankroll(),w.sb_wager()];
  actions();select('Compare & simulate');select('Your simulation');select('Session');select('Rounds');
  number(1000,100000000,9);select('Back');select('Run simulation');
  assert.equal(view(),'LongRunEvDetails');hold(1);
  assert(rows().includes('Pause / resume'));select('View graph');
  returnToGame('Burn');charts();select('Expected results');assert.equal(view(),'LongRunEv','reopening an unfinished custom run does not replace it with the short default study');
  actions();select('Compare & simulate');select('Bankroll $1k vs $10k');
  assert.equal(view(),'LongRunEvSetup');assert.deepEqual(rows(),['Keep current run','Open study and stop run']);
  assert.equal(item(),'Keep current run','replacement defaults to preserving the active custom run');tap();
  assert(rows().includes('Current run'),'cancelling replacement preserves the running job');
  select('Current run');hold(1);assert(rows().includes('Pause / resume'));
  select('Stop and keep results');hold(1);
  assert(!rows().includes('Pause / resume')&&!rows().includes('Stop and keep results'),'inactive runs hide dead controls');
  assert.deepEqual([w.sb_rounds(),w.sb_bankroll(),w.sb_wager()],beforeCustom,'simulation setup, replacement and stop preserve the live table');
  // Replay genuine native button/tick tapes through the public WASM ABI.
  // Ordinary and doubled hands have one result; split totals and insurance
  // retain distinct accounting rather than disappearing with the extra row.
  for(const result of pairedGolden.results){
    boot(result.seed);
    for(const [op,mask,dt]of result.steps){if(op===0)buttons(mask,dt);else tick(dt);}
    assert.equal(w.sb_phase(),5);assert.equal(w.sb_rounds(),result.rounds);
    assert.equal(w.sb_bankroll(),BigInt(result.bankroll_cents));assert.equal(w.sb_wager(),BigInt(result.wager_cents));
    assert.equal(digest(capture()),result.frame_sha256,`${result.kind}: native result text, stake and insurance accounting survive WASM`);
    const money=w.sb_bankroll();
    tap(2);
    if(result.kind==='split'){
      assert.equal(view(),'Table');assert.equal(digest(capture()),result.other_hand_sha256,'Grey reviews the other split hand with its separate round total');
      assert.equal(w.sb_bankroll(),money);tap(2);assert.equal(digest(capture()),result.frame_sha256,'reviewing all split hands returns to the same result');
    }else assert.equal(view(),'Wager','an ordinary result retains the familiar wager shortcut');
    assert.equal(w.sb_bankroll(),money,'reviewing results or selecting a wager never settles twice');
  }
  // Native checkpoints cover the default Fast900ms split dwell, both queued
  // double draws, split aces/21, and a held/released old-hand press. The exact
  // native cue sequence also catches skipped or repeated card sounds.
  let flowKind,flowSteps=0;
  for(const point of pairedGolden.split_flows){
    if(point.kind!==flowKind){boot(point.seed);flowKind=point.kind;flowSteps=0;}
    for(const [op,mask,dt]of point.steps.slice(flowSteps)){if(op===0)buttons(mask,dt);else tick(dt);}
    flowSteps=point.steps.length;
    assert.equal(w.sb_phase(),point.phase);assert.equal(w.sb_rounds(),point.rounds);
    assert.equal(w.sb_bankroll(),BigInt(point.bankroll_cents));assert.equal(w.sb_wager(),BigInt(point.wager_cents));
    assert.equal(digest(capture()),point.frame_sha256,`${point.kind}/${point.checkpoint}: native split reveal or consumed release tail matches`);
    const cues=[];for(let cue;(cue=w.sb_sound());)cues.push(cue);
    assert.deepEqual(cues,point.cues,`${point.kind}/${point.checkpoint}: native card/menu cues match exactly`);
  }
  // Lots of actual shuffle/deal/stand/settle/cut cycles through the public ABI.
  let totalRounds = 0;
  for (let seed = 1; seed <= 48; seed++) {
    boot(seed);
    const target = 150;
    let guard = 0;
    while (w.sb_rounds() < target) {
      assert(++guard < 20000, `seed ${seed}: ${view()} phase ${w.sb_phase()}`);
      if (view() === 'Cut' || view() === 'Burn') tap();
      else if (view() === 'Table') {
        if ([1, 2, 3, 5].includes(w.sb_phase())) tap();
      } else throw new Error(`unexpected view ${view()}`);
      tick(650);
      w.sb_render();
      let queued = 0, sound;
      while ((sound = w.sb_sound())) { assert(sound >= 1 && sound <= 14); assert(++queued < 16); }
      assert(w.sb_bankroll() >= 0n);
      if (w.sb_bankroll() < 500n && [1, 5].includes(w.sb_phase())) {
        // End this funded run; bankroll exhaustion is an expected outcome.
        break;
      }
      if (view() === 'Refill') { tap(); }
    }
    totalRounds += w.sb_rounds();
    assert(w.sb_bankroll() >= 0n);
    const packet = save(); assert.equal(packet.length, SIZE);
    assert.equal(w.memory.buffer.byteLength, 16 * 1024 * 1024);
    w.sb_render();
    assert.notDeepEqual(Buffer.from(new Uint8Array(w.memory.buffer, w.sb_frame(), 64800)), initialFrame);
  }
  console.log(`PASS: standalone Rust WASM, real100-round opening andSuggestedSetups/Back; six explicit native-golden presentation pages withGreywrap/Topics/holds, matched custom-job pause/resume through380 extra story/setup/nested/replacement ticks, preserved underlying short opening and two exact same-horizon paired comparisons, paired gain/loss graphs with raw-balance Summary/POINT parity, loss/gain editors and scale-domain locks, guarded custom-run replacement/reopen, preserved legacy catalog/carousel, native ordinary/double/insured/split result tapes and19 split reveal/held-tail/card-cue checkpoints, faded menu-preview focus/wrap, high-limit presets/funding/scaled wagers, explicit checkpoint inspection, four-task menus/repeat zoom, RGB565 frame, holds/chords/cancellation, ${seatedRounds} seven-seat rounds,14 PCM clips,V1–V8 migrations,${totalRounds} normal rounds/48 seeds.`);
})().catch(error => { console.error(error); process.exitCode = 1; });
