use orion_js::UiRuntime;

pub fn click_target(runtime: &mut UiRuntime, class: &str) {
    let Some(&target) = runtime.ui.elements_by_class(class).first() else {
        return;
    };
    let Some([x, y, width, height]) = runtime.ui.node_box(target) else {
        return;
    };
    let (center_x, center_y) = (x + width / 2.0, y + height / 2.0);
    let _ = runtime.pointer_move(center_x, center_y);
    let _ = runtime.pointer_down(center_x, center_y);
    let _ = runtime.pointer_up(center_x, center_y);
}
