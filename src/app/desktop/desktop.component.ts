import { Component, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';

export interface DesktopIcon {
    id: string;
    name: string;
    colorClass: string;
    iconSymbol: string;
}

@Component({
    selector: 'app-desktop',
    standalone: true,
    imports: [CommonModule],
    templateUrl: './desktop.component.html',
    styleUrls: ['./desktop.component.css']
})
export class DesktopComponent implements OnInit {
    desktopIcons: DesktopIcon[] = [
    { id: 'computer', name: 'My Computer', colorClass: 'bg-blue-500', iconSymbol: '💻' },
    { id: 'terminal', name: 'Terminal', colorClass: 'bg-green-500', iconSymbol: '⚡' },
    { id: 'browser', name: 'Web Browser', colorClass: 'bg-orange-500', iconSymbol: '🌐' },
];

ngOnInit(): void {
// Desktop initializations hook here
}

onIconDoubleClick(icon: DesktopIcon): void {
    console.log('Executing link for shortcut: ${icon.id}',icon.id);
    }
}