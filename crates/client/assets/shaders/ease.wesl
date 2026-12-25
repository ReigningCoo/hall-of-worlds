// A value going steadily from one to another by Bevy's clock, so its material
// is written when it sets off and not every frame. Matches `Ease` in
// hall_view/ease.rs.

// Bevy's clock starts again every hour.
const HOUR: f32 = 3600.0;

// How far along something begun at `start` and taking `length` seconds is,
// 0 to 1 (1 if it takes no time).
fn along(start: f32, length: f32, now: f32) -> f32 {
    if length <= 0.0 {
        return 1.0;
    }
    var gone = now - start;
    if gone < 0.0 {
        gone += HOUR;
    }
    return clamp(gone / length, 0.0, 1.0);
}

// `ease`: from, to, when it set off, how long it takes.
fn eased(ease: vec4<f32>, now: f32) -> f32 {
    return mix(ease.x, ease.y, along(ease.z, ease.w, now));
}
