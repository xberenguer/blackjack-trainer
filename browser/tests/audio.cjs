const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
(async()=>{
 const golden=require('./audio-golden.json'),root=path.resolve(__dirname,'..');
 const {instance:{exports:w}}=await WebAssembly.instantiate(fs.readFileSync(path.join(root,'stardust-rust.wasm')),{});
 const hash=pcm=>{let h=14695981039346656037n;for(const n of pcm)for(const b of [n&255,(n>>8)&255])h=BigInt.asUintN(64,(h^BigInt(b))*1099511628211n);return h;};
 w.sb_boot(73,0);
 const master=Math.trunc((w.sb_audio_volume()*255+50)/100);
 const f32=Math.fround,rateQ8=5644768;
 const gain=f32(f32(f32(f32(2/rateQ8)/2**28)*master**2)*255**2);
 let count=0;for(let cue=1;cue<=14;cue++){
  const [rate,samples,rawHash,scaledHash]=golden[cue-1].map(BigInt);assert.equal(BigInt(w.sb_audio_rate(cue)),rate);assert.equal(BigInt(w.sb_audio_samples(cue)),samples);
  // The raw ABI returns a byte pointer. Wasm linkers may place it at an odd address.
  const view=new DataView(w.memory.buffer,w.sb_audio_data(cue),2*Number(samples));
  const raw=new Int16Array(Number(samples));
  const scaled=new Int16Array(Number(samples));
  for(let i=0;i<raw.length;i++){
   raw[i]=view.getInt16(i*2,true);
   scaled[i]=w.sb_audio_scaled_sample(cue,i);
   const expected=Math.trunc(f32(f32(raw[i]*gain)*rateQ8))>>8;
   assert.equal(w.sb_audio_playback_sample(cue,i),expected);
  }
  assert.equal(hash(raw),rawHash);assert.equal(hash(scaled),scaledHash);count+=scaled.length;
  assert.equal(w.sb_audio_scaled_sample(cue,Number(samples)),0);
  assert.equal(w.sb_audio_playback_sample(cue,Number(samples)),0);
 }
 for(const cue of [0,15,0xffffffff])assert.equal(w.sb_audio_scaled_sample(cue,0),0);
 console.log(`PASS all14 raw/scaled PCM golden hashes, ${count} samples; original fixed gain, exact WebAudio sample accessor and bounded indices.`);
})().catch(e=>{console.error(e);process.exitCode=1;});
