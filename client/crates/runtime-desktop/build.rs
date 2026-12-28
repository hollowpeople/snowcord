#[path = "../platform.rs"] mod platform;

fn main() {
   platform::aliases();
   let path = "src/native/assets/oneko/oneko.gif";
   println!("cargo:rerun-if-changed={path}");
   let mut options = gif::DecodeOptions::new();
   options.set_color_output(gif::ColorOutput::RGBA);
   let mut decoder = options.read_info(std::io::Cursor::new(include_bytes!(
      "src/native/assets/oneko/oneko.gif"
   ))).expect("bundled Oneko sheet decodes");
   let frame = decoder.read_next_frame().expect("bundled GIF frame decodes")
      .expect("bundled GIF contains a frame");
   assert_eq!((frame.left, frame.top, frame.width, frame.height), (0, 0, 256, 128));
   assert_eq!(frame.buffer.len(), 256 * 128 * 4);
   let mut pixels = Vec::with_capacity(frame.buffer.len());
   for rgba in frame.buffer.chunks_exact(4) {
      let pixel = if rgba[3] == 0 {
         [1, 1, 1, 0]
      } else {
         [rgba[2], rgba[1], rgba[0], 255]
      };
      pixels.extend_from_slice(&pixel);
   }
   let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
   std::fs::write(out.join("oneko.bgra"), pixels).expect("write decoded Oneko sheet");
}
