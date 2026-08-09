import { Routes } from '@angular/router';
import { DesktopComponent } from './desktop/desktop.component';
import { TaskbarComponent } from './taskbar/taskbar.component';

export const routes: Routes = [
  { path: 'desktop', component: DesktopComponent },
  { path: 'taskbar', component: TaskbarComponent },
  { path: '', redirectTo: '/desktop', pathMatch: 'full' }
];
