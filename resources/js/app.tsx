import '../css/app.css';
import { FluxProvider } from '@fluxui-dev/react/inertia';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';
import { configureEcho } from '@laravel/echo-react';

// Live props need a Reverb server. Without one, pages still render and refresh on navigation.
const realtime = Boolean(import.meta.env.VITE_REVERB_APP_KEY);

if (realtime) {
    configureEcho({
        broadcaster: 'reverb',
        namespace: false,
    });
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    live: realtime ? echo() : undefined,
    withApp: (app) => <FluxProvider>{app}</FluxProvider>,
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
