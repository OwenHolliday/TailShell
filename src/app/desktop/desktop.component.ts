import { Component, computed, inject, input, OnInit, signal } from '@angular/core';
import { CommonModule, NgClass } from '@angular/common';
import { invoke } from '@tauri-apps/api/core';
import { desktopDir } from '@tauri-apps/api/path';
import { openPath} from '@tauri-apps/plugin-opener'
import { ContextMenuService } from '../shared/context.service';
import { DragDropModule } from '@angular/cdk/drag-drop';
import { FileInfo } from '../shared/files.interface';

@Component({
    selector: 'app-icon',
    imports: [CommonModule, DragDropModule],
    standalone: true,
    templateUrl:'./desktop.icon.html',
})

export class Icon implements OnInit{
    message: string = '';
    shortcutPath = input<string>();
    public trueIcons = signal<FileInfo[]>([]);
    contextMenu = inject(ContextMenuService);

    async ngOnInit(): Promise<void> 
    {
        const icons = await this.getDirectoryIcons(await desktopDir())
        this.trueIcons.set(icons);
        console.log("icons", this.trueIcons);
    }

    async getDirectoryIcons(path: string): Promise<FileInfo[]>
    {
        try {
            return await invoke<FileInfo[]>('parse_directory', {dirPath: path})
        } catch (error)
        {
            console.error('Failed to fetch files:', error);
            return[];
        }
    }

    async onIconDoubleClick(icon: FileInfo): Promise<void> {
        await openPath(icon.path);
        console.log('Executing link for shortcut: ', icon?.path);
    }

    async callRust(arg: string) {
    try {
            // Invoke the Rust function defined above
            const response = await invoke('greet', { name: arg });
            this.message = response as string;
        } catch (error) {
            console.error('Error invoking Rust:', error);
        }
        console.log('Rust call: ', this.message);
    }
}

@Component({
    selector: 'app-desktop',
    standalone: true,
    imports: [CommonModule, Icon],
    templateUrl: './desktop.component.html',
})

export class DesktopComponent extends Icon {


}