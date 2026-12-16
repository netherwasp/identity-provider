import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';
import { provideRouter, withRouterConfig } from '@angular/router';
import { routes } from './app.routes';
import { provideOptimus } from '@openng/optimus-ui/config';
import Identifier from '../assets/themes/identifier';

document.documentElement.classList.add('app-dark'); 

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideRouter(routes, withRouterConfig({defaultQueryParamsHandling: 'preserve'})),
    provideOptimus({
      theme: {
        preset: Identifier,
        options: {
          prefix: 'i',
          darkModeSelector: '.app-dark',
          cssLayer: false,
        },
      },
    }),
  ],
};