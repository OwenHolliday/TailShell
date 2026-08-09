import { Component, OnInit, OnDestroy, signal } from '@angular/core';
import { CommonModule } from '@angular/common';

@Component({
  selector: 'app-taskbar',
  standalone: true,
  imports: [CommonModule],
  templateUrl: './taskbar.component.html',
  styleUrls: ['./taskbar.component.css']
})
export class TaskbarComponent implements OnInit, OnDestroy {
  currentTime = signal('');
  currentDate = signal('');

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
