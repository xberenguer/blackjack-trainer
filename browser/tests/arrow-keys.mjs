// The real keyboard adapter used by app.js, including cross-screen held keys.
import assert from 'node:assert/strict';
import {arrowBit, createArrowKeys} from '../arrow-keys.js';

for (const view of ['Cut','Table','Menu','LongRunEvSetup','LongRunEvDetails','Saving','StorageRetry']) {
  assert.equal(arrowBit('ArrowLeft',view),2,`${view}: preserve Grey`);
  assert.equal(arrowBit('ArrowRight',view),1,`${view}: preserve Blue`);
}
assert.equal(arrowBit('ArrowLeft','LongRunEv'),1,'graph setup or inspection previous is Blue');
assert.equal(arrowBit('ArrowRight','LongRunEv'),2,'graph next is Grey');
assert.equal(arrowBit('Enter','LongRunEv'),0);
assert.equal(arrowBit('ArrowLeft','LongRunEvDetails',true),1,'presentation setup is Blue');
assert.equal(arrowBit('ArrowRight','LongRunEvDetails',true),2,'presentation next is Grey');

let view='LongRunEv',presentation=false;
const pressed=new Map(),calls=[],masks=[];
const keys=createArrowKeys(()=>view,(id,bit,down)=>{
  calls.push({id,bit,down});
  if(down)pressed.set(id,bit);else pressed.delete(id);
  masks.push([...pressed.values()].reduce((a,b)=>a|b,0));
},()=>presentation);
const event=(key,repeat=false)=>({key,repeat,prevented:false,preventDefault(){this.prevented=true;}});
let e=event('ArrowLeft');keys.keydown(e);assert(e.prevented);
view='LongRunEvSetup'; // A held Blue opened chart actions.
keys.keydown(event('ArrowLeft',true));
keys.keydown(event('ArrowLeft')); // Duplicate non-repeat must not retarget either.
keys.keyup(event('ArrowLeft'));
assert.deepEqual(calls,[{id:'key:ArrowLeft',bit:1,down:true},{id:'key:ArrowLeft',bit:1,down:false}]);
assert.deepEqual(masks,[1,0]);

view='LongRunEv';calls.length=0;masks.length=0;
keys.keydown(event('ArrowLeft'));keys.keydown(event('ArrowRight'));
view='Table';keys.keyup(event('ArrowLeft'));keys.keyup(event('ArrowRight'));
assert.deepEqual(masks,[1,3,2,0],'both keys and staggered releases preserve the original chord');
assert.equal(calls[2].bit,1);assert.equal(calls[3].bit,2);

calls.length=0;masks.length=0;view='Table';
keys.keydown(event('ArrowRight')); // Ordinary Blue.
view='LongRunEv';keys.keyup(event('ArrowRight'));
assert.deepEqual(calls.map(c=>c.bit),[1,1],'release does not become graph Grey');
keys.keydown(event('ArrowRight'));assert.equal(calls.at(-1).bit,2,'a fresh graph press uses the new mapping');
keys.cancel();pressed.clear(); // app.js cancel clears its source map and cancels Rust controls.
const cancelledCalls=calls.length;
keys.keyup(event('ArrowRight'));assert.equal(calls.length,cancelledCalls,'cancelled release cannot manufacture input');
view='Table';keys.keydown(event('ArrowRight'));assert.equal(calls.at(-1).bit,1,'blur cancellation permits a fresh keydown');
keys.keyup(event('ArrowRight'));
e=event('Enter');keys.keydown(e);keys.keyup(e);assert(!e.prevented);
calls.length=0;masks.length=0;view='LongRunEvDetails';presentation=true;
keys.keydown(event('ArrowLeft'));
presentation=false; // A hold left the presentation for Topics or chart actions.
keys.keyup(event('ArrowLeft'));
assert.deepEqual(calls.map(c=>c.bit),[1,1],'leaving the presentation retains the original Blue release');
keys.keydown(event('ArrowLeft'));keys.keyup(event('ArrowLeft'));
assert.deepEqual(calls.slice(-2).map(c=>c.bit),[2,2],'ordinary detail pages keep the existing mapping');
presentation=true;keys.keydown(event('ArrowRight'));view='LongRunEvSetup';presentation=false;keys.keyup(event('ArrowRight'));
assert.deepEqual(calls.slice(-2).map(c=>c.bit),[2,2],'presentation Grey release remains Grey after a hold changes context');
console.log('PASS browser arrows: graph and presentation setup/next, explicit point previous/next, unchanged other detail/game/menu mappings, cached cross-view holds/releases, chords, repeats and cancellation.');
