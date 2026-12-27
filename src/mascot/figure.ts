import { DoubleSide, Group, Mesh, PlaneGeometry, ShaderMaterial, Texture } from "three";
import { CAST } from "./cast";

// One drawing on a finely divided card. The shader bends the card, so hair, head and legs move.
const vertexShader = `
uniform float headTilt;
uniform float headShift;
uniform float breath;
uniform float sway;
uniform float dangle;
varying vec2 vUv;
void main() {
    vUv = uv;
    vec3 p = position;
    float torso = smoothstep(0.34, 0.6, p.y) * (1.0 - smoothstep(0.68, 0.74, p.y));
    p.x *= 1.0 + breath * torso;
    p.y += breath * 0.35 * smoothstep(0.34, 0.7, p.y);
    float loose = smoothstep(0.11, 0.2, abs(p.x)) * smoothstep(0.5, 0.62, p.y);
    p.x += sway * loose * (1.15 - p.y);
    float head = smoothstep(0.69, 0.78, p.y);
    vec2 neck = vec2(0.0, 0.71);
    float a = headTilt * head;
    vec2 d = p.xy - neck;
    p.xy = neck + vec2(d.x * cos(a) - d.y * sin(a), d.x * sin(a) + d.y * cos(a));
    p.x += headShift * head;
    float legs = 1.0 - smoothstep(0.0, 0.36, p.y);
    p.x += dangle * legs;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
}`;
const fragmentShader = `
uniform sampler2D map;
varying vec2 vUv;
void main() {
    vec4 color = texture2D(map, vUv);
    if (color.a < 0.02) discard;
    gl_FragColor = color;
    #include <colorspace_fragment>
}`;

export type View = "front" | "side" | "back" | "closed" | "happy";

export class Figure {
    readonly root = new Group();
    readonly uniforms = {
        map: { value: CAST[0].look.front }, headTilt: { value: 0 }, headShift: { value: 0 },
        breath: { value: 0 }, sway: { value: 0 }, dangle: { value: 0 },
    };
    who = 0;

    constructor() {
        const geometry = new PlaneGeometry(510 / 1056, 1, 24, 64);
        geometry.translate(0, 0.5, 0);
        const material = new ShaderMaterial({ uniforms: this.uniforms, vertexShader, fragmentShader, transparent: true, side: DoubleSide });
        const card = new Mesh(geometry, material);
        card.frustumCulled = false;
        this.root.add(card);
    }

    show(view: View): void {
        const look = CAST[this.who].look;
        let map: Texture = look.front;
        if (view === "side") map = look.side;
        else if (view === "back") map = look.back;
        else if (view === "closed") map = look.closed;
        else if (view === "happy") map = look.happy;
        this.uniforms.map.value = map;
    }
}
