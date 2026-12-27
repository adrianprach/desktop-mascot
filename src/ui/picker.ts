import "./picker.css";
import { CAST } from "../mascot/cast";

const row = document.createElement("div");
row.className = "picker";
document.body.appendChild(row);
const buttons: HTMLElement[] = [];

export function buildPicker(choose: (index: number) => void): void {
    for (let i = 0; i < CAST.length; i++) {
        const button = document.createElement("button");
        button.className = "pick";
        button.setAttribute("aria-label", CAST[i].label);
        const image = document.createElement("img");
        image.setAttribute("src", CAST[i].icon);
        button.appendChild(image);
        button.addEventListener("click", () => choose(i));
        row.appendChild(button);
        buttons.push(button);
    }
}
export function markChosen(index: number): void {
    for (let i = 0; i < buttons.length; i++) buttons[i].className = i === index ? "pick chosen" : "pick";
}
