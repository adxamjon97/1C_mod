#version 440
// Backdrop: domain-warped fractal Perlin noise, tinted with three colours, plus faint film grain.
// Octaves are rotated by the golden angle so their grids never line up (no visible lattice).
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float time;
    float aspect;
    float strength;
    vec4 colorA;
    vec4 colorB;
    vec4 colorC;
};

vec2 grad(vec2 p) {
    p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)));
    return -1.0 + 2.0 * fract(sin(p) * 43758.5453123);
}

float perlin(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0); // Perlin's quintic fade
    float a = dot(grad(i), f);
    float b = dot(grad(i + vec2(1.0, 0.0)), f - vec2(1.0, 0.0));
    float c = dot(grad(i + vec2(0.0, 1.0)), f - vec2(0.0, 1.0));
    float d = dot(grad(i + vec2(1.0, 1.0)), f - vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

const float GOLDEN_ANGLE = 2.39996323; // radians
const mat2 ROT = mat2(cos(GOLDEN_ANGLE), sin(GOLDEN_ANGLE), -sin(GOLDEN_ANGLE), cos(GOLDEN_ANGLE));

float fbm(vec2 p) {
    float v = 0.0;
    float amp = 0.5;
    for (int i = 0; i < 5; ++i) {
        v += amp * perlin(p);
        p = ROT * p * 2.0 + vec2(1.7, 9.2);
        amp *= 0.5;
    }
    return v;
}

void main() {
    vec2 p = qt_TexCoord0 * vec2(aspect, 1.0) * 1.8;
    vec2 q = vec2(fbm(p + 0.030 * time), fbm(p + vec2(5.2, 1.3) - 0.023 * time));
    float n = fbm(p + 1.7 * q + 0.015 * time);
    float t = clamp(0.5 + 1.1 * n, 0.0, 1.0);

    vec3 col = mix(colorA.rgb, colorB.rgb, smoothstep(0.15, 0.85, t));
    col = mix(col, colorC.rgb, smoothstep(0.45, 0.95, length(q) * 1.4));

    float grain = fract(sin(dot(qt_TexCoord0 * 913.7 + fract(time), vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
    float a = strength * (0.25 + 0.75 * t);
    fragColor = vec4((col + grain * 0.04) * a, a) * qt_Opacity; // premultiplied alpha
}
