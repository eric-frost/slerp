// The built-in studio's walls: a darker floor, grey walls and a lighter
// ceiling, without the light panels.  ibl.wgsl adds the panels to light
// scenes; scene.wgsl draws the walls alone behind them, so turning the
// camera towards a panel doesn't flood the background with its glow.
fn studio_walls(d: vec3f) -> vec3f {
    let y = d.y;
    var c = mix(vec3f(0.04, 0.04, 0.043), vec3f(0.155, 0.16, 0.175), smoothstep(-0.3, 0.3, y));
    c += vec3f(0.04, 0.041, 0.043) * smoothstep(0.3, 1.0, y);
    return c;
}

