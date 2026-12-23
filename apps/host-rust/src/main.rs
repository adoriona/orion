mod messages;
mod render;
mod shop;

use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;

use orion_js::{Bundle, Error, HostSchema, Limits, Permissions, UiRuntime};
use render::Gpu;
use shop::Shop;

const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 400.0;
const FRAME_MS: f64 = 16.0;
const SETTLE_FRAMES: usize = 4;
const RESTOCK: (i64, i64) = (3, 2);

const OPENED: &[(&str, &str)] = &[("coins", "40")];
const DENIED: &[(&str, &str)] = &[
    ("coins", "40"),
    (
        "message",
        "host command shop.buy failed: shop.buy needs the command:gameplay permission",
    ),
];
const DENIED_SHOT: &str = "denied.png";
const FINAL_SHOT: &str = "final.png";
const REQUESTED: &str = "requested";
const GRANTED: &str = "granted";
const BOUGHT: &[(&str, &str)] = &[
    ("coins", "28"),
    ("message", "Bought Lantern, 28 coins left"),
];
const RESTOCKED: &[(&str, &str)] = &[("message", "Map restocked (+2)")];

struct Session {
    runtime: UiRuntime,
    shop: Shop,
    now: f64,
}

impl Session {
    fn settle(&mut self) -> Result<(), Error> {
        for _ in 0..SETTLE_FRAMES {
            self.runtime.update(self.now)?;
            self.shop.handle_commands(&mut self.runtime)?;
            self.now += FRAME_MS;
        }
        Ok(())
    }

    fn expect(&self, expects: &[(&str, &str)]) -> Result<(), String> {
        let ui = &self.runtime.ui;
        for &(class, want) in expects {
            let got = ui
                .elements_by_class(class)
                .first()
                .and_then(|&id| ui.text_content(id))
                .unwrap_or_default();
            if got != want {
                return Err(messages::expected(class, want, &got));
            }
            println!("{}", messages::passed(class, &got));
        }
        Ok(())
    }

    fn click(&mut self, class: &str) -> Result<(), String> {
        let ui = &self.runtime.ui;
        let [x, y, w, h] = ui
            .elements_by_class(class)
            .first()
            .and_then(|&id| ui.node_box(id))
            .ok_or_else(|| messages::missing(class))?;
        let (x, y) = (x + w / 2.0, y + h / 2.0);
        let text = |e: Error| e.to_string();
        if !self.runtime.pointer_move(x, y).map_err(text)? {
            return Err(messages::not_over(class));
        }
        self.runtime.pointer_down(x, y).map_err(text)?;
        self.runtime.pointer_up(x, y).map(drop).map_err(text)
    }
}

fn report(requested: Permissions, granted: Permissions) {
    println!("{}", messages::permissions(REQUESTED, &requested.names()));
    println!("{}", messages::permissions(GRANTED, &granted.names()));
}

fn shot(gpu: &mut Option<Gpu>, runtime: &mut UiRuntime, dir: Option<&str>, name: &str) {
    if let (Some(gpu), Some(dir)) = (gpu, dir) {
        let path = Path::new(dir).join(name);
        gpu.write_png(runtime, &path);
        println!("{}", messages::wrote(&path.display().to_string()));
    }
}

fn run(bundle_dir: &str, schema_path: &str, out: Option<&str>) -> Result<(), String> {
    let text = |e: Error| e.to_string();
    let schema =
        std::fs::read_to_string(schema_path).map_err(|e| messages::unreadable(schema_path, e))?;
    let bundle = Bundle::read(Path::new(bundle_dir)).map_err(text)?;
    let mut runtime = bundle
        .runtime(Rc::new(|_, message: &str| eprintln!("{message}")))
        .map_err(text)?;
    let schema = HostSchema::from_json(&schema)?;
    bundle.check_host(&schema).map_err(text)?;
    runtime.set_limits(Limits::COMMUNITY);
    runtime.set_permissions(Permissions::SILENT.intersect(bundle.permissions));
    runtime.set_host(schema).map_err(text)?;
    runtime.load(&bundle.entry, &bundle.source).map_err(text)?;
    runtime.ui.set_viewport(WIDTH, HEIGHT, 1.0);
    let mut gpu = out.map(|_| Gpu::new(WIDTH as u32, HEIGHT as u32));
    let mut session = Session {
        runtime,
        shop: Shop::new(),
        now: 0.0,
    };
    Shop::register_textures(&mut session.runtime).map_err(text)?;
    session.shop.publish(&mut session.runtime).map_err(text)?;
    session.settle().map_err(text)?;
    report(
        bundle.permissions,
        session.runtime.permissions().unwrap_or_default(),
    );
    session.expect(OPENED)?;
    session.click("buy")?;
    session.settle().map_err(text)?;
    session.expect(DENIED)?;
    shot(&mut gpu, &mut session.runtime, out, DENIED_SHOT);
    println!("{}", messages::PLAYER_ACCEPTS);
    session.runtime.set_permissions(bundle.permissions);
    report(bundle.permissions, bundle.permissions);
    session.click("buy")?;
    session.settle().map_err(text)?;
    session.expect(BOUGHT)?;
    session
        .shop
        .restock(&mut session.runtime, RESTOCK.0, RESTOCK.1)
        .map_err(text)?;
    session.settle().map_err(text)?;
    session.expect(RESTOCKED)?;
    shot(&mut gpu, &mut session.runtime, out, FINAL_SHOT);
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = match args.as_slice() {
        [_, _] => None,
        [_, _, flag, path] if flag == messages::OUT_FLAG => Some(path.as_str()),
        _ => {
            eprintln!("{}", messages::USAGE);
            return ExitCode::from(2);
        }
    };
    match run(&args[0], &args[1], out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
