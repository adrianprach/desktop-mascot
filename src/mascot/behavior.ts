import { Group, Mesh, MeshBasicMaterial, Vector2 } from "three";
import * as s from "clay/modeling";
import { scene, storage } from "clay";
import { hush, isTalking, placeBubble, placeSnores, say } from "../ui/bubble";
import { camera, halfHeight, halfWidth, screenX, screenY, shadow, stageX, stageY } from "../stage";
import { buildPicker, markChosen } from "../ui/picker";
import { CAST } from "./cast";
import { Figure } from "./figure";

export type Mode = "idle" | "walk" | "sleep" | "held" | "fall" | "sulk";

const GRAVITY = 7;
const SLEEP_AFTER = 45;

const girl = new Figure();
scene.add(girl.root);

type Save = { affection: number; character: string };
const save = storage.get<Save>("mascot", { affection: 0, character: "original" });

let mode: Mode = "idle";
let clock = 0;
let modeTime = 0;
let nextMove = 5;
let nextLine = 14;
let quiet = 0;
let targetX = 0;
let fallSpeed = 0;
let squash = 0;
let blinkIn = 2;
let happy = 0;
let surprised = 0;
let direction = 1;
let pokes = 0;
let swing = 0;
let lastX = 0;

let pointerX = window.innerWidth / 2;
let pointerY = window.innerHeight / 2;
let pressed = false;
let pressX = 0;
let pressY = 0;
let rubbed = 0;

const starShape: Vector2[] = [];
for (let i = 0; i < 10; i++) {
    const a = Math.PI * i / 5;
    const size = i % 2 === 0 ? 34 : 15;
    starShape.push(new Vector2(Math.sin(a) * size, Math.cos(a) * size));
}
const starMesh = s.extrude("star", starShape, 6, { both: true }).mesh as Mesh;
starMesh.material = new MeshBasicMaterial({ color: 0xffc23d });
starMesh.rotation.x = Math.PI / 2;

type Star = { view: Group; age: number; drift: number };
const stars: Star[] = [];
for (let i = 0; i < 8; i++) {
    const view = new Group();
    view.add(starMesh.clone());
    view.visible = false;
    scene.add(view);
    stars.push({ view, age: 9, drift: 0 });
}

function pick(lines: string[]): string { return lines[Math.floor(Math.random() * lines.length)]; }
function enter(next: Mode): void { mode = next; modeTime = 0; }
function ease(from: number, to: number, rate: number, dt: number): number { return from + (to - from) * (1 - Math.exp(-rate * dt)); }

function overHead(): boolean {
    return Math.hypot(stageX(pointerX) - girl.root.position.x, stageY(pointerY) - girl.root.position.y - 0.84) < 0.18;
}
function overGirl(): boolean {
    const dx = Math.abs(stageX(pointerX) - girl.root.position.x);
    const dy = stageY(pointerY) - girl.root.position.y;
    return overHead() || (dx < 0.19 && dy > 0 && dy < 0.7);
}
function wake(): void {
    quiet = 0;
    if (mode !== "sleep") return;
    enter("idle");
    say(pick(CAST[girl.who].lines.woken));
}
function pat(): void {
    if (mode === "sleep") { wake(); return; }
    happy = 1.8;
    quiet = 0;
    save.affection += 1;
    storage.set<Save>("mascot", save);
    let made = 0;
    for (const star of stars) {
        if (star.age < 1.4 || made === 3) continue;
        star.age = -made * 0.12;
        star.drift = Math.random() * 0.5 - 0.25;
        star.view.position.set(girl.root.position.x + star.drift, girl.root.position.y + 1.0, 0.35);
        made += 1;
    }
    if (!isTalking()) say(pick(CAST[girl.who].lines.pat));
    if (mode === "walk") enter("idle");
}
function poke(): void {
    if (mode === "sleep") { wake(); return; }
    if (mode === "sulk") { squash = 0.05; return; }
    quiet = 0;
    pokes += 1;
    if (pokes >= 4) {
        pokes = 0;
        enter("sulk");
        say(pick(CAST[girl.who].lines.sulk));
        return;
    }
    surprised = 0.7;
    fallSpeed = 1.5;
    enter("fall");
    say(pick(CAST[girl.who].lines.poke));
}

document.addEventListener("pointermove", event => {
    const moved = Math.hypot(event.clientX - pointerX, event.clientY - pointerY);
    pointerX = event.clientX;
    pointerY = event.clientY;
    if (pressed && mode !== "held" && Math.hypot(pointerX - pressX, pointerY - pressY) > 10) {
        enter("held");
        quiet = 0;
        say(pick(CAST[girl.who].lines.held));
    }
    if (pressed || !overHead()) return;
    rubbed += moved;
    if (rubbed > 220) {
        rubbed = 0;
        pat();
    }
});
document.addEventListener("pointerdown", event => {
    pointerX = event.clientX;
    pointerY = event.clientY;
    if (!overGirl()) return;
    pressed = true;
    pressX = pointerX;
    pressY = pointerY;
});
document.addEventListener("pointerup", () => {
    if (!pressed) return;
    pressed = false;
    if (mode === "held") {
        fallSpeed = 0;
        enter("fall");
    } else {
        poke();
    }
});

function choose(index: number): void {
    girl.who = index;
    save.character = CAST[index].id;
    storage.set<Save>("mascot", save);
    markChosen(index);
    quiet = 0;
    pokes = 0;
    happy = 0;
    squash = 0.2;
    if (mode !== "fall") enter(girl.root.position.y > 0 ? "fall" : "idle");
    say(pick(CAST[index].lines.hello));
}
buildPicker(choose);
choose(Math.max(0, CAST.findIndex(character => character.id === save.character)));

function chooseNext(): void {
    const edge = Math.max(0, halfWidth() - 0.35);
    if (quiet > SLEEP_AFTER) {
        hush();
        enter("sleep");
    } else if (edge > 0.1) {
        targetX = (Math.random() * 2 - 1) * edge;
        direction = Math.sign(targetX - girl.root.position.x);
        enter("walk");
    }
    nextMove = 6 + Math.random() * 7;
}

function move(dt: number): void {
    const root = girl.root;
    if (mode === "sulk") {
        if (modeTime > 5) enter("idle");
    } else if (mode === "idle") {
        if (modeTime > nextMove) chooseNext();
        nextLine -= dt;
        if (nextLine <= 0) {
            say(pick(CAST[girl.who].lines.idle));
            nextLine = 25 + Math.random() * 30;
        }
    } else if (mode === "walk") {
        const gap = targetX - root.position.x;
        const step = 0.3 * dt;
        if (Math.abs(gap) <= step) { root.position.x = targetX; enter("idle"); }
        else root.position.x += Math.sign(gap) * step;
    } else if (mode === "held") {
        const top = 0.62 + halfHeight() - 1.1;
        const edge = halfWidth() - 0.2;
        root.position.x = ease(root.position.x, Math.max(-edge, Math.min(edge, stageX(pointerX))), 16, dt);
        root.position.y = ease(root.position.y, Math.max(0, Math.min(top, stageY(pointerY) - 0.8)), 16, dt);
    } else if (mode === "fall") {
        fallSpeed -= GRAVITY * dt;
        root.position.y += fallSpeed * dt;
        if (root.position.y <= 0) {
            root.position.y = 0;
            squash = Math.min(0.22, Math.abs(fallSpeed) * 0.07);
            if (fallSpeed < -2) say(pick(CAST[girl.who].lines.landed));
            enter("idle");
        }
    }
}

function animate(dt: number): void {
    const root = girl.root;
    const walking = mode === "walk";
    const airborne = mode === "held" || mode === "fall";
    const asleep = mode === "sleep";
    const speed = dt > 0 ? (root.position.x - lastX) / dt : 0;
    lastX = root.position.x;

    const card = girl.uniforms;
    swing = ease(swing, mode === "held" ? Math.max(-0.45, Math.min(0.45, speed * 0.25)) : 0, 7, dt);
    // Walking is a paper-doll waddle: small hops with a rock from foot to foot.
    const step = Math.sin(clock * 9);
    root.rotation.z = -swing + (walking ? step * 0.045 : 0);
    squash = ease(squash, 0, 7, dt);
    const hop = walking ? Math.abs(step) * 0.018 : 0;
    // The side drawings face left.
    root.scale.set((walking && direction > 0 ? -1 : 1) * (1 + squash * 0.6), 1 - squash, 1);
    root.children[0].position.y = hop;

    const lookX = Math.max(-1, Math.min(1, (stageX(pointerX) - root.position.x) / 0.9));
    const attentive = mode === "idle";
    card.breath.value = Math.sin(clock * (asleep ? 1.5 : 2.3)) * (asleep ? 0.022 : 0.013);
    card.headShift.value = ease(card.headShift.value, attentive ? lookX * 0.008 : 0, 6, dt);
    const nod = asleep ? 0.13 + Math.sin(clock * 0.75) * 0.03 : happy > 0 ? Math.sin(clock * 6) * 0.07 : attentive ? -lookX * 0.05 + Math.sin(clock * 0.9) * 0.012 : 0;
    card.headTilt.value = ease(card.headTilt.value, nod, 6, dt);
    card.sway.value = ease(card.sway.value, Math.sin(clock * 1.9) * 0.02 + (walking ? 0.05 + step * 0.03 : 0) - swing * 0.2, 7, dt);
    card.dangle.value = ease(card.dangle.value, airborne ? Math.sin(clock * 8) * 0.022 - swing * 0.12 : 0, 10, dt);

    blinkIn -= dt;
    if (blinkIn < -0.13) blinkIn = 1.8 + Math.random() * 3.5;
    happy = Math.max(0, happy - dt);
    surprised = Math.max(0, surprised - dt);
    pokes = modeTime > 5 ? 0 : pokes;
    if (walking) girl.show("side");
    else if (mode === "sulk") girl.show("back");
    else if (asleep) girl.show("closed");
    else if (happy > 0) girl.show("happy");
    else girl.show(blinkIn < 0 && surprised <= 0 ? "closed" : "front");

    for (const star of stars) {
        star.age += dt;
        star.view.visible = star.age > 0 && star.age < 1.4;
        if (!star.view.visible) continue;
        star.view.position.y += dt * 0.32;
        star.view.position.x += Math.sin(star.age * 5 + star.drift * 9) * dt * 0.12;
        const size = Math.min(1, star.age * 6) * Math.min(1, (1.4 - star.age) * 4);
        star.view.scale.setScalar(Math.max(0.01, size));
    }

    shadow.position.x = root.position.x;
    const near = Math.max(0.35, 1 - root.position.y * 0.6);
    shadow.scale.set(near, 1, near * 0.75);
}

export function update(dt: number): void {
    clock += dt;
    modeTime += dt;
    quiet += dt;
    rubbed = Math.max(0, rubbed - dt * 60);
    camera.aspect = window.innerWidth / window.innerHeight;
    camera.updateProjectionMatrix();
    move(dt);
    animate(dt);
    const x = screenX(girl.root.position.x);
    const y = screenY(girl.root.position.y + 1.04);
    placeBubble(x, y, dt);
    placeSnores(x, y, clock, mode === "sleep");
}

/** State for test scripts. */
export function status(): { mode: Mode; x: number; y: number; affection: number; who: number } {
    return { mode, x: girl.root.position.x, y: girl.root.position.y, affection: save.affection, who: girl.who };
}
