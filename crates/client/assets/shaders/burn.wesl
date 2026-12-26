// Stone burnt outwards from lines in it: a gate's from its mithril veins
// (`gate_stone.wesl`), and any other stone's from whatever field traces its
// lines. Nothing here gives light: burnt stone is only as bright as `light`.

import super::value_noise::noise;

// How ragged the burn's front is, wide and fine (in the field's own units).
const RAGGED: f32 = 0.09;
const RAGGED_FINE: f32 = 0.035;
// The burn's colours (times the light on the stone): charred through beside
// the lines, ashen in patches, and scorched brown at the front.
const CHAR: vec3<f32> = vec3<f32>(0.035, 0.032, 0.034);
const ASH: vec3<f32> = vec3<f32>(0.15, 0.145, 0.14);
const SCORCH: vec3<f32> = vec3<f32>(0.3, 0.17, 0.09);

// How far the front has got from the lines when a stone is burnt this much
// (0 to 1), so about that share of it is burnt: most of a noise field lies
// near its middle value, so the last of it is much further off.
fn front(burn: f32) -> f32 {
    return 0.1 * burn + 0.36 * pow(burn, 4.0);
}

struct Burnt {
    colour: vec3<f32>,
    // How burnt the stone is here, 0 to 1.
    share: f32,
}

// Stone coloured `whole` as `burn` (0 whole, 1 burnt through) leaves it at
// `p`, `away` from the nearest line in the field tracing them, which changes
// by `change` over a pixel. `light` is how bright the stone is lit, `ashen` how
// pale its patches of ash are, 0 to 1.
fn burnt(
    whole: vec3<f32>,
    p: vec2<f32>,
    away: f32,
    change: f32,
    burn: f32,
    light: f32,
    ashen: f32,
) -> Burnt {
    var out: Burnt;
    let reach = front(burn);
    // Straighter as it closes on the lines, so the last of it lies along them.
    let rough = min(burn * 3.0, 1.0);
    let ragged = away
        + ((noise(p * 7.0 + vec2<f32>(13.0, 2.0)) - 0.5) * RAGGED
            + (noise(p * 29.0 + vec2<f32>(1.0, 19.0)) - 0.5) * RAGGED_FINE) * rough;
    let soft = 0.012 + 0.03 * burn + change;
    out.share = (1.0 - smoothstep(reach - soft * 0.5, reach + soft, ragged)) * min(burn * 20.0, 1.0);
    let ash = smoothstep(0.45, 0.75, noise(p * 4.0 + vec2<f32>(7.0, 23.0)) * 0.7
        + noise(p * 17.0) * 0.3);
    let edge = smoothstep(reach - soft * 1.5 - 0.02, reach, ragged);
    let charred = mix(mix(CHAR, ASH, ash * ashen), SCORCH, edge) * light;
    out.colour = mix(whole, charred, out.share);
    return out;
}
