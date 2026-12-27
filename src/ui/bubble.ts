import "./bubble.css";

const bubble = document.createElement("div");
bubble.className = "bubble";
document.body.appendChild(bubble);
let remaining = 0;

const snores: HTMLElement[] = [];
for (let i = 0; i < 3; i++) {
    const z = document.createElement("div");
    z.className = "snore";
    z.textContent = "z";
    document.body.appendChild(z);
    snores.push(z);
}

export function say(line: string): void {
    bubble.textContent = line;
    bubble.className = "bubble shown";
    remaining = 1.8 + line.length * 0.05;
}
export function hush(): void { remaining = 0; bubble.className = "bubble"; }
export function isTalking(): boolean { return remaining > 0; }

export function placeBubble(x: number, y: number, dt: number): void {
    const margin = 140;
    const left = Math.max(margin, Math.min(window.innerWidth - margin, x));
    bubble.style.left = `${Math.round(left)}px`;
    bubble.style.top = `${Math.round(Math.max(70, y))}px`;
    if (remaining > 0) {
        remaining -= dt;
        if (remaining <= 0) hush();
    }
}

export function placeSnores(x: number, y: number, clock: number, asleep: boolean): void {
    for (let i = 0; i < snores.length; i++) {
        const t = (clock * 0.35 + i / 3) % 1;
        const z = snores[i];
        z.style.opacity = asleep ? `${Math.sin(t * Math.PI)}` : "0";
        z.style.left = `${Math.round(x + 50 + t * 45 + Math.sin(t * 7) * 6)}px`;
        z.style.top = `${Math.round(y + 30 - t * 80)}px`;
        z.style.fontSize = `${Math.round(16 + t * 16)}px`;
    }
}
