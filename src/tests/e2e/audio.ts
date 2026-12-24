const RATE = 8000;

/** Uncompressed file with a steady tone, which every browser plays. */
export function tone(seconds: number): Buffer {
  const size = RATE * seconds * 2;
  const file = Buffer.alloc(44 + size);
  file.write('RIFF', 0);
  file.writeUInt32LE(36 + size, 4);
  file.write('WAVEfmt ', 8);
  file.writeUInt32LE(16, 16);
  file.writeUInt16LE(1, 20);
  file.writeUInt16LE(1, 22);
  file.writeUInt32LE(RATE, 24);
  file.writeUInt32LE(RATE * 2, 28);
  file.writeUInt16LE(2, 32);
  file.writeUInt16LE(16, 34);
  file.write('data', 36);
  file.writeUInt32LE(size, 40);
  for (let sample = 0; sample < RATE * seconds; sample += 1) {
    file.writeInt16LE(Math.round(4000 * Math.sin((sample * Math.PI) / 10)), 44 + sample * 2);
  }
  return file;
}
