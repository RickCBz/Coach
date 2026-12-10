import { Component } from "@angular/core";
import { HomeComponent } from "./home.component";

/** La ventana «Abrir». El panel sobre el juego no usa Angular: lo dibuja Rust (src-tauri/src/panel.rs). */
@Component({
  selector: "app-root",
  imports: [HomeComponent],
  template: `<app-home />`,
})
export class AppComponent {}
