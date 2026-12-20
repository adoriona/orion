mod auto_click;
mod bundle;
mod controls;
mod golden;
mod gpu;
mod headless;
mod layers;
mod messages;
mod options;
mod overlay;
mod sample_host;
mod script;
mod stats;
mod window;

fn main() {
    let options = options::parse();
    if options.headless {
        headless::run(&options);
    } else {
        window::run(options);
    }
}
