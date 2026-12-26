/**
 * Small stand-ins for the two packages that the compilers of oma-code come in.
 * Other programs wrote them, so that they test more than our own idea of the
 * formats.
 */

/**
 * As npm packs it, by Python: a folder, a path of more than 100 characters. It
 * has `tsrs` where its package has it, and `tsc` where that of the compiler
 * before it had it.
 */
export const NPM_PACKAGE = Buffer.from(
  `
  H4sIAAAAAAAC/+2ZTQrCMBBGs/YUOUHNNGkKepoYg/iDLU0FQby7Qa1gEcVFYtXvLTJlNoV+vOlA
  amPXZuHGLCIiUBbFuQb69cFzKZVgvGAJ2PnWNOGV7D+pr/lfa7by1TZG/lqpJ/nn9/kTadKMC+Qf
  ncORgT+m87/1jY85/5/7r3r+i7wQ8D8FMXMH3+V/5vZuGP6TkPAf/oOE/i+qIflPBP/hP0jl/2Y5
  CzPAfmj/l/39X5OE/2n8t5AA/nf+R1kB3vefZAn/4T+Izty5ehzlCBMlm2etf+k/KdW7/5G5ztWX
  +98N1tsHGWr+dmMax2219S03E07TEXrooXfp4Q8BAAAAgF/jBKz6uf8AKAAA
`,
  "base64",
);

/** A wheel, by `zip`: its extra fields differ in the list and at the file. */
export const TY_WHEEL = Buffer.from(
  `
  UEsDBAoAAAAAAAAAmF0AAAAAAAAAAAAAAAAOABwAdHkvX19pbml0X18ucHlVVAkAA9DFK2vQxStr
  dXgLAAEE9QEAAAQAAAAAUEsDBBQAAAAIAAAAmF3LLLebCAAAAFoAAAAYABwAdHktMS41LjAuZGF0
  YS9zY3JpcHRzL3R5VVQJAAPQxStr0MUra3V4CwABBPUBAAAEAAAAACupVCihDQIAUEsDBBQAAAAI
  AAAAmF3LLLebCAAAAFoAAAAcABwAdHktMS41LjAuZGF0YS9zY3JpcHRzL3R5LmV4ZVVUCQAD0MUr
  a9DFK2t1eAsAAQT1AQAABAAAAAArqVQooQ0CAFBLAQIeAwoAAAAAAAAAmF0AAAAAAAAAAAAAAAAO
  ABgAAAAAAAAAAACkgQAAAAB0eS9fX2luaXRfXy5weVVUBQAD0MUra3V4CwABBPUBAAAEAAAAAFBL
  AQIeAxQAAAAIAAAAmF3LLLebCAAAAFoAAAAYABgAAAAAAAEAAACkgUgAAAB0eS0xLjUuMC5kYXRh
  L3NjcmlwdHMvdHlVVAUAA9DFK2t1eAsAAQT1AQAABAAAAABQSwECHgMUAAAACAAAAJhdyyy3mwgA
  AABaAAAAHAAYAAAAAAABAAAApIGiAAAAdHktMS41LjAuZGF0YS9zY3JpcHRzL3R5LmV4ZVVUBQAD
  0MUra3V4CwABBPUBAAAEAAAAAFBLBQYAAAAAAwADABQBAAAAAQAAAAA=
`,
  "base64",
);
