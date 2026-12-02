import { Badge, Button, Callout, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { KeyIcon } from '@fluxui-dev/react/icons';
import { Head, usePage } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';

const endpoints = [
    ['GET', '/api/monitors'],
    ['GET', '/api/monitors/{id}'],
    ['POST', '/api/incidents/{id}/acknowledgement'],
] as const;

export default function ApiToken({ hasToken }: { hasToken: boolean }) {
    const { token } = usePage().flash;

    return (
        <AppLayout>
            <Head title="API token" />

            <Heading size="xl" level={1}>
                API token
            </Heading>
            <Text className="mt-2 mb-6">Read monitors and acknowledge incidents from scripts and on-call tools.</Text>

            <div className="flex max-w-2xl flex-col gap-6">
                {token && (
                    <>
                        <Callout
                            variant="warning"
                            icon={KeyIcon}
                            heading="Copy your new token now"
                            text="It is shown only once. Generating another one replaces it."
                        />
                        <Input label="Token" value={token} readOnly copyable />
                    </>
                )}

                <Card className="flex flex-col gap-4">
                    <div>
                        <Heading>{hasToken ? 'A token is active' : 'No token yet'}</Heading>
                        <Text className="mt-1">
                            {hasToken
                                ? 'Regenerating revokes the current token right away.'
                                : 'Generate a token to call the API.'}
                        </Text>
                    </div>
                    <div className="flex gap-2">
                        <Button href="/settings/api-token" method="post" variant="primary">
                            {hasToken ? 'Regenerate token' : 'Generate token'}
                        </Button>
                        {hasToken && (
                            <Button href="/settings/api-token" method="delete" variant="danger">
                                Revoke
                            </Button>
                        )}
                    </div>
                </Card>

                <Card>
                    <Heading>Endpoints</Heading>
                    <Text className="mt-1 mb-4">
                        Send the token in an <code>Authorization: Bearer &lt;token&gt;</code> header.
                    </Text>
                    <ul className="flex flex-col gap-2 font-mono text-sm">
                        {endpoints.map(([method, path]) => (
                            <li key={path} className="flex items-center gap-2">
                                <Badge size="sm">{method}</Badge>
                                {path}
                            </li>
                        ))}
                    </ul>
                </Card>
            </div>
        </AppLayout>
    );
}
