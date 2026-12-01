mod bench;
mod bulb;
mod draw;
mod geom;
mod house;
mod light_shows;
mod one_house;
mod palette;
mod scene;
mod shows;
mod street;
mod street_mode;
mod tree;

fn main() {
    std::fs::create_dir_all("out").expect("could not create output directory");
    draw::init_fonts();
    match std::env::args().nth(1).as_deref() {
        None | Some("all") => {
            one_house::run();
            light_shows::run();
            street_mode::run();
        }
        Some("house") => one_house::run(),
        Some("shows") => light_shows::run(),
        Some("street") => street_mode::run(),
        Some("chart") => street_mode::speed_chart(),
        Some(other) => {
            eprintln!("unknown command: {other}\nusage: cargo run --release [all|house|shows|street|chart]");
            std::process::exit(2);
        }
    }
}
