const { writeFileSync } = require('fs');
const { deflateSync, crc32 } = require('zlib');

function createPng(width, height, filepath) {
  function makeChunk(type, data) {
    const len = Buffer.alloc(4);
    len.writeUInt32BE(data.length);
    const typeAndData = Buffer.concat([Buffer.from(type), data]);
    const crc = Buffer.alloc(4);
    crc.writeInt32BE(crc32(typeAndData));
    return Buffer.concat([len, typeAndData, crc]);
  }

  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;  // bit depth
  ihdr[9] = 2;  // color type (RGB)
  ihdr[10] = 0; // compression
  ihdr[11] = 0; // filter
  ihdr[12] = 0; // interlace

  // Raw image data: filter byte + RGB pixels per row
  const rawRows = [];
  for (let y = 0; y < height; y++) {
    const row = [0]; // filter: none
    for (let x = 0; x < width; x++) {
      row.push(0x3b, 0x82, 0xf6); // blue
    }
    rawRows.push(Buffer.from(row));
  }
  const raw = Buffer.concat(rawRows);
  const idat = makeChunk('IDAT', deflateSync(raw));
  const iend = makeChunk('IEND', Buffer.alloc(0));

  writeFileSync(filepath, Buffer.concat([sig, makeChunk('IHDR', ihdr), idat, iend]));
}

createPng(32, 32, 'icons/32x32.png');
createPng(128, 128, 'icons/128x128.png');
createPng(256, 256, 'icons/128x128@2x.png');
console.log('PNGs created');

// Create minimal ICO with the 32x32 PNG embedded
const png32 = require('fs').readFileSync('icons/32x32.png');
const ico = Buffer.alloc(6 + 16 + png32.length);
ico.writeUInt16LE(0, 0);  // reserved
ico.writeUInt16LE(1, 2);  // type: ICO
ico.writeUInt16LE(1, 4);  // count: 1
// Directory entry
ico[6] = 32;   // width
ico[7] = 32;   // height
ico[8] = 0;    // colors
ico[9] = 0;    // reserved
ico.writeUInt16LE(1, 10);  // planes
ico.writeUInt16LE(32, 12); // bpp
ico.writeUInt32LE(png32.length, 14); // size
ico.writeUInt32LE(22, 18); // offset (6 header + 16 entry)
png32.copy(ico, 22);
writeFileSync('icons/icon.ico', ico);
console.log('ICO created');
