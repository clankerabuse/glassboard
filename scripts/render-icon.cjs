// npm.cmd install --prefix target/branding @resvg/resvg-js@2.6.2
const {Resvg}=require('../target/branding/node_modules/@resvg/resvg-js');
const fs=require('node:fs');
const src=fs.readFileSync('branding/Glassboard.svg');
const sizes=[16,20,24,32,40,48,64,96,128,256];
const header=Buffer.alloc(6+16*sizes.length);
header.writeUInt16LE(1,2);
header.writeUInt16LE(sizes.length,4);
const buffers=[header];
let offset=header.length;
for(const [i,size] of [...sizes,44,50,150,300,1024].entries()){
 const png=new Resvg(src,{fitTo:{mode:'width',value:size}}).render().asPng();
 if(i>=sizes.length){fs.writeFileSync('branding/Logo'+size+'.png',png);continue}
 const p=6+16*i;
 header[p]=header[p+1]=size%256;
 header.writeUInt16LE(1,p+4);
 header.writeUInt16LE(32,p+6);
 header.writeUInt32LE(png.length,p+8);
 header.writeUInt32LE(offset,p+12);
 buffers.push(png);
 offset+=png.length;
}
fs.writeFileSync('branding/Glassboard.ico',Buffer.concat(buffers));
