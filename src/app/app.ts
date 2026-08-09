import { Component } from '@angular/core';
import { Location } from '@angular/common';
import { RouterOutlet } from '@angular/router';
import { TaskbarComponent } from './taskbar/taskbar.component';
import { DesktopComponent } from './desktop/desktop.component';
import { window } from 'rxjs';

@Component({
  selector: 'app-root',
  imports: [RouterOutlet, TaskbarComponent, DesktopComponent],
  templateUrl: './app.html',
  styleUrl: './app.css'
})
export class App {
  windowLabel = (window as any).TAURI_WINDOW_LABEL || '';
  path = location.pathname
  isDesktop() {
    this.windowLabel.startsWith('desktop_');
    return this.path == '/desktop';
  }

  isTaskbar() {
    return this.path == '/taskbar';
  }
}
