use std::path::PathBuf;

use crate::messages;

const DEFAULT_BUILD: &str = "apps/counter/dist";
const DEFAULT_SIZE: (u32, u32) = (800, 600);
const DEFAULT_CLICK_CLASS: &str = "primary";
const DEFAULT_STEP_EVERY: u64 = 10;

pub struct Options {
    pub dist: PathBuf,
    pub headless: bool,
    pub frames: Option<u64>,
    pub auto_click: Option<u64>,
    pub size: (u32, u32),
    pub shot: Option<PathBuf>,
    pub record: Option<PathBuf>,
    pub timings: Option<PathBuf>,
    pub scroll: Option<f32>,
    pub expect: Option<(String, String)>,
    pub expect_error: Option<String>,
    pub click: String,
    pub golden: Option<PathBuf>,
    pub update_golden: bool,
    pub script: Option<String>,
    pub step_every: u64,
    pub text_scale: f32,
    pub accessibility: Option<PathBuf>,
}

impl Options {
    pub fn clicks_on(&self, frame: u64) -> bool {
        self.auto_click
            .is_some_and(|n| frame > 0 && frame.is_multiple_of(n))
    }
}

pub fn parse() -> Options {
    let mut options = Options {
        dist: PathBuf::from(DEFAULT_BUILD),
        headless: false,
        frames: None,
        auto_click: None,
        size: DEFAULT_SIZE,
        shot: None,
        record: None,
        timings: None,
        scroll: None,
        expect: None,
        expect_error: None,
        click: DEFAULT_CLICK_CLASS.into(),
        golden: None,
        update_golden: false,
        script: None,
        step_every: DEFAULT_STEP_EVERY,
        text_scale: 1.0,
        accessibility: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .unwrap_or_else(|| panic!("{arg} {}", messages::NEEDS_VALUE))
        };
        match arg.as_str() {
            "--headless" => options.headless = true,
            "--frames" => options.frames = Some(value().parse().expect(messages::BAD_FRAMES)),
            "--auto-click" => {
                options.auto_click = Some(value().parse().expect(messages::BAD_AUTO_CLICK))
            }
            "--size" => options.size = parse_size(&value()),
            "--shot" => options.shot = Some(value().into()),
            "--record" => options.record = Some(value().into()),
            "--timings" => options.timings = Some(value().into()),
            "--scroll" => options.scroll = Some(value().parse().expect(messages::BAD_SCROLL)),
            "--expect" => options.expect = Some(parse_expectation(&value())),
            "--expect-error" => options.expect_error = Some(value()),
            "--click" => options.click = value(),
            "--golden" => options.golden = Some(value().into()),
            "--update-golden" => options.update_golden = true,
            "--script" => options.script = Some(value()),
            "--step-every" => options.step_every = value().parse().expect(messages::BAD_STEP_EVERY),
            "--text-scale" => options.text_scale = value().parse().expect(messages::BAD_TEXT_SCALE),
            "--accessibility" => options.accessibility = Some(value().into()),
            other => options.dist = PathBuf::from(other),
        }
    }
    options
}

fn parse_size(value: &str) -> (u32, u32) {
    let (width, height) = value.split_once('x').expect(messages::BAD_SIZE);
    (
        width.parse().expect(messages::BAD_SIZE),
        height.parse().expect(messages::BAD_SIZE),
    )
}

fn parse_expectation(value: &str) -> (String, String) {
    let (class, text) = value.split_once('=').expect(messages::BAD_EXPECT);
    (class.into(), text.into())
}
