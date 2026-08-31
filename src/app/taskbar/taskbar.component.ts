import { Component, OnInit, OnDestroy, signal, inject } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FileInfo } from '../shared/files.interface';
import { invoke } from '@tauri-apps/api/core';
import { openPath } from '@tauri-apps/plugin-opener';
import { ContextMenuService } from '../shared/context.service';

@Component({
    selector: 'app-icon',
    imports: [CommonModule],
    standalone: true,
    templateUrl:'./taskbar.icon.html',
})
export class Icon implements OnInit {
  public taskbarIcons = signal<FileInfo[]>([]);
  
  async ngOnInit(): Promise<void> {
    const icons = await this.getTaskbarIcons()
    this.taskbarIcons.set(icons);
    console.log("icons", this.taskbarIcons);
  }

  async getTaskbarIcons(): Promise<FileInfo[]>
  {
      try {
          return await invoke<FileInfo[]>('active_taskbar_icons')
      } catch (error)
      {
          console.error('Failed to fetch files:', error);
          return[];
      }
  }

  async onIconClick(icon: FileInfo): Promise<void> {
      await openPath(icon.path);
      console.log('Executing link for shortcut: ', icon?.path);
  }
}

@Component({
  selector: 'app-taskbar',
  standalone: true,
  imports: [CommonModule, Icon],
  templateUrl: './taskbar.component.html',
})
export class TaskbarComponent implements OnInit, OnDestroy {
  currentTime = signal('');
  currentDate = signal('');
  contextMenu = inject(ContextMenuService);

  private clockIntervalId: ReturnType<typeof setInterval> | null = null;

  ngOnInit(): void {
    this.updateClock();
    this.clockIntervalId = setInterval(() => this.updateClock(), 1000);
  }

  ngOnDestroy(): void {
    if (this.clockIntervalId !== null) {
      clearInterval(this.clockIntervalId);
    }
  }

  private updateClock(): void {
    const now = new Date();

    this.currentTime.set(now.toLocaleTimeString([], {
      hour: '2-digit',
      minute: '2-digit'
    }));

    this.currentDate.set(now.toLocaleDateString([], {
      month: '2-digit',
      day: '2-digit',
      year: 'numeric'
    }));
  }
}
