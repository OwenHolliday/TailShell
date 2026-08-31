import {ApplicationConfig, inject, provideAppInitializer} from '@angular/core';
import {provideRouter} from '@angular/router';
import {routes} from './app.routes';
import { ContextMenuService } from './shared/context.service';

export const appConfig: ApplicationConfig = {
  providers: [
    provideAppInitializer(() => {
      const menuService = inject(ContextMenuService);
      return menuService.loadConfig();
    }),
    provideRouter(routes),
  ]
};
