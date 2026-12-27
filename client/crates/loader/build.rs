#[path = "winres.rs"] mod winres;

fn main() {
   winres::embed(
      winres::Kind::Dll,
      "phoenix.dll",
      "Snowcord runtime for Discord Phoenix",
      None,
   );
}
