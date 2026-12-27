import { Color, Mesh, MeshBasicMaterial, PerspectiveCamera } from "three";
import { renderer, scene } from "clay";
import * as s from "clay/modeling";

renderer.pixelRatio = window.devicePixelRatio;
scene.background = new Color(0xefdcdc);

const EYE_LEVEL = 0.62;
const DISTANCE = 3.7;
export const camera = new PerspectiveCamera(26, 1.5, 0.1, 40);
camera.position.set(0, EYE_LEVEL, DISTANCE);
scene.add(camera);
renderer.camera = camera;

function disc(name: string, diameter: number, color: number, y: number, opacity: number): Mesh {
    const mesh = s.cylinder(name, diameter, 2).mesh as Mesh;
    mesh.material = new MeshBasicMaterial({ color, transparent: opacity < 1, opacity });
    mesh.position.y = y;
    scene.add(mesh);
    return mesh;
}
const floor = disc("floor", 16000, 0xe0c3c6, -0.02, 1);
floor.position.z = -4;
export const shadow = disc("shadow", 330, 0x7a4a68, 0.001, 0.28);

export function halfHeight(): number { return Math.tan(13 * Math.PI / 180) * DISTANCE; }
export function halfWidth(): number { return halfHeight() * window.innerWidth / window.innerHeight; }
/** Screen point to the plane she stands on. */
export function stageX(clientX: number): number { return (clientX / window.innerWidth * 2 - 1) * halfWidth(); }
export function stageY(clientY: number): number { return EYE_LEVEL + (1 - clientY / window.innerHeight * 2) * halfHeight(); }
export function screenX(x: number): number { return (x / halfWidth() + 1) / 2 * window.innerWidth; }
export function screenY(y: number): number { return (1 - (y - EYE_LEVEL) / halfHeight()) / 2 * window.innerHeight; }
