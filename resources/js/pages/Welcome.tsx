import { Button, Card, Heading, Link, Text } from '@fluxui-dev/react';
import { Head, usePage } from '@inertiajs/react';

import laravel from '../../images/laravel.svg';

interface Props {
    laravelVersion: string;
}

const links = [
    { label: 'Laravel Rust documentation', href: 'https://laravel.com/rust/docs' },
    { label: 'Flux for React documentation', href: 'https://fluxui.dev/react/docs/installation' },
    { label: 'Laravel Cloud', href: 'https://cloud.laravel.com' },
];

export default function Welcome({ laravelVersion }: Props) {
    const { auth } = usePage().props;

    return (
        <div className="flex min-h-dvh flex-col bg-zinc-50 p-6 dark:bg-zinc-900">
            <Head title="Welcome" />

            <header className="flex w-full justify-end gap-2">
                {auth.user ? (
                    <Button href="/dashboard" size="sm">
                        Dashboard
                    </Button>
                ) : (
                    <>
                        <Button href="/login" size="sm" variant="ghost">
                            Log in
                        </Button>
                        <Button href="/register" size="sm" variant="primary">
                            Register
                        </Button>
                    </>
                )}
            </header>

            <main className="flex flex-1 items-center justify-center py-10">
                <Card size="lg" className="w-full max-w-lg">
                    <img src={laravel} alt="Laravel" className="h-8 w-auto dark:invert" />

                    <Heading size="lg" level={1} className="mt-8">
                        Authentication starter kit
                    </Heading>
                    <Text className="mt-2">
                        A simple example of registration, login, and password reset, built with Laravel Rust and Flux
                        for React.
                    </Text>

                    <ul className="mt-6 flex flex-col gap-2">
                        {links.map((link) => (
                            <li key={link.href}>
                                <Link href={link.href} external>
                                    {link.label}
                                </Link>
                            </li>
                        ))}
                    </ul>

                    <Text size="sm" variant="subtle" className="mt-8">
                        Laravel Rust v{laravelVersion}
                    </Text>
                </Card>
            </main>
        </div>
    );
}
