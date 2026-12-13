// The three low bits indicate withdrawn sources. The build evaluates all
// eight combinations in Rust. Playback reveals the first edit in two beats.
export const story = [
  { mask: 6, pending: true, text: "A piece of evidence arrives." },
  { mask: 6, text: "It supports the first claim. One requirement remains." },
  { mask: 2, text: "The other claim gains support. The decision becomes possible." },
  { mask: 0, text: "A second, independent source supports the first claim." },
  { mask: 1, text: "The original source is withdrawn." },
  { mask: 1, text: "The decision holds. The second source is now essential." },
];
