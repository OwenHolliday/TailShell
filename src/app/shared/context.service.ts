import { Service } from '@angular/core';
import { Menu, MenuItem, PredefinedMenuItem } from '@tauri-apps/api/menu';

interface MenuConfigItem {
  id?: string;
  text?: string;
  type: 'item' | 'separator';
}

interface MenuConfigMap {
  [key: string]: MenuConfigItem[];
}

@Service()
export class ContextMenuService {
  private config: MenuConfigMap = {};

  async loadConfig() {
    try {
      const response = await fetch('menu-config.json');
      this.config = await response.json();
    } catch (error) {
      console.error('Failed to load menu configuration JSON:', error);
    }
  }

  async showContextMenu(event: MouseEvent, contextKey: string) {
    event.preventDefault();
    event.stopPropagation();
    console.log("Context menu!");
    const itemsConfig = this.config[contextKey] || this.config['default'] || [];
    const menuItems: any[] = [];

    // Correctly build asynchronous Tauri v2 object instances
    for (const item of itemsConfig) {
      if (item.type === 'separator') {
        const separator = await PredefinedMenuItem.new({ item: 'Separator' });
        menuItems.push(separator);
      } else if (item.id && item.text) {
        const menuItem = await MenuItem.new({
          id: item.id,
          text: item.text,
          action: (id) => this.handleMenuAction(id) // Binds event instantly to native action
        });
        menuItems.push(menuItem);
      }
    }

    if (menuItems.length === 0) return;

    // Build and display the constructed native instance
    const menu = await Menu.new({ items: menuItems });
    await menu.popup();
  }

  private handleMenuAction(actionId: string) {
    console.log(`Action triggered natively: ${actionId}`);
    // Handle application routing or state adjustments here
  }
}