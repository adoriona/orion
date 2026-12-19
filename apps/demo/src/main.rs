mod auto_click;
mod bundle;
mod gpu;
mod headless;
mod messages;
mod options;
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
