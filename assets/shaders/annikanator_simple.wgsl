@group(2) @binding(0) var<uniform> seed: vec4<f32>;

struct FragmentInput {
    @builtin(position) position: vec4<f32>,
};

fn hash(p: vec2<f32>) -> vec2<f32> // replace this by something better
{
    let p2 = vec2<f32>(dot(p,vec2<f32>(127.1,311.7)), dot(p,vec2<f32>(269.5,183.3)));
    return -1.0 + 2.0 * fract(sin(p2) * 43758.5453123);
}

fn simplex2d(p: vec2<f32>) -> f32 {
    let K1 = 0.366025404; // (sqrt(3) - 1) / 2;
    let K2 = 0.211324865; // (3 - sqrt(3)) / 6;
    let i = floor(p + (p.x + p.y) * K1);
    let a = p - i + (i.x + i.y) * K2;
    let o = step(a.yx, a.xy);
    let b = a - o + K2;
    let c = a - 1.0 + 2.0 * K2;
    let h = max(0.5 - vec3<f32>(dot(a,a), dot(b,b), dot(c,c)), vec3<f32>(0.0));
    let n = h * h * h * h * vec3<f32>(dot(a, hash(i + 0.0)), dot(b, hash(i + o)), dot(c, hash(i+1.0)));
    return dot(n, vec3<f32>(70.0));
}

fn random3(c: vec3<f32>) -> vec3<f32> {
    var j = 4096.0 * sin(dot(c,vec3(17.0, 59.4, 15.0)));
    var r = vec3<f32>(0.0);
    r.z = fract(512.0*j);
    j *= 0.125;
    r.x = fract(512.0*j);
    j *= 0.125;
    r.y = fract(512.0*j);
    return r - 0.5;
}

/* skew constants for 3d simplex functions */
const F3 = 0.3333333;
const G3 = 0.1666667;

/* 3d simplex noise */
fn simplex3d(p: vec3<f32>) -> f32 {
    /* 1. find current tetrahedron T and it's four vertices */
    /* s, s+i1, s+i2, s+1.0 - absolute skewed (integer) coordinates of T vertices */
    /* x, x1, x2, x3 - unskewed coordinates of p relative to each of T vertices*/

    /* calculate s and x */
    let s = floor(p + dot(p, vec3(F3)));
    let x = p - s + dot(s, vec3(G3));

    /* calculate i1 and i2 */
    let e = step(vec3(0.0), x - x.yzx);
    let i1 = e*(1.0 - e.zxy);
    let i2 = 1.0 - e.zxy*(1.0 - e);

    /* x1, x2, x3 */
    let x1 = x - i1 + G3;
    let x2 = x - i2 + 2.0 * G3;
    let x3 = x - 1.0 + 3.0 * G3;

    /* 2. find four surflets and store them in d */
    var w = vec4<f32>(0.0);
    var d = vec4<f32>(0.0);

    /* calculate surflet weights */
    w.x = dot(x, x);
    w.y = dot(x1, x1);
    w.z = dot(x2, x2);
    w.w = dot(x3, x3);

    /* w fades from 0.6 at the center of the surflet to 0.0 at the margin */
    w = max(0.6 - w, vec4<f32>(0.0));

    /* calculate surflet components */
    d.x = dot(random3(s), x);
    d.y = dot(random3(s + i1), x1);
    d.z = dot(random3(s + i2), x2);
    d.w = dot(random3(s + 1.0), x3);

    /* multiply d by w^4 */
    w *= w;
    w *= w;
    d *= w;

    /* 3. return the sum of the four surflets */
    return dot(d, vec4(52.0));
}

/* const matrices for 3d rotation */
const rot1 = mat3x3<f32>(-0.37, 0.36, 0.85, -0.14, -0.93, 0.34, 0.92, 0.01, 0.4);
const rot2 = mat3x3<f32>(-0.55, -0.39, 0.74, 0.33, -0.91, -0.24, 0.77, 0.12, 0.63);
const rot3 = mat3x3<f32>(-0.71, 0.52, -0.47, -0.08, -0.72, -0.68, -0.7, -0.45, 0.56);

/* directional artifacts can be reduced by rotating each octave */
fn simplex3d_fractal(m: vec3<f32>) -> f32
{
    return 0.5333333 * simplex3d(m*rot1)
         + 0.2666667 * simplex3d(2.0 * m * rot2)
         + 0.1333333 * simplex3d(4.0 * m * rot3)
         + 0.0666667 * simplex3d(8.0 * m);
}

@fragment
fn main(input: FragmentInput) -> @location(0) vec4<f32> {
    let position = vec3<f32>(input.position.xyz) * 0.000001;
    let fractal_position = vec3<f32>(input.position.xyz) * 0.01;

    let seed = seed.x * 50.0;
    let prioritize: f32 = (sin(simplex3d(seed + position) * 10.0) + 1.0) / 2.0;

    var min_red = 0.0;
    var min_green = 0.0;
    var min_blue = 0.0;

    var max_red = 1.0;
    var max_green = 1.0;
    var max_blue = 1.0;

    if (prioritize < 0.33) {
        min_red = 0.95;
        max_green = 0.25;
        max_blue = 0.25;
    } else if (prioritize >= 0.33 && prioritize < 0.67) {
        min_green = 0.95;
        max_red = 0.25;
        max_blue = 0.25;
    } else {
        min_blue = 0.95;
        max_red = 0.25;
        max_green = 0.25;
    }

    let noise = vec3<f32>(clamp(simplex3d(seed + position), min_red, max_red), clamp(simplex3d((seed + 1.0) + position), min_green, max_green), clamp(simplex3d((seed + 2.0) + position), min_blue, max_blue));
    return vec4<f32>(noise, 1.0);
}