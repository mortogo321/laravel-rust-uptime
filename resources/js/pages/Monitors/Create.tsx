import { Button, Heading, Text } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';

import { MonitorFields } from '@/components/MonitorFields';
import AppLayout from '@/layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <Head title="New monitor" />

            <Heading size="xl" level={1}>
                New monitor
            </Heading>
            <Text className="mt-2 mb-6">
                The URL is requested on a schedule, and an incident opens when it keeps failing.
            </Text>

            <Form action="/monitors" method="post" className="flex max-w-2xl flex-col gap-6">
                <MonitorFields />

                <div className="flex gap-2">
                    <Button type="submit" variant="primary">
                        Create monitor
                    </Button>
                    <Button href="/monitors" variant="ghost">
                        Cancel
                    </Button>
                </div>
            </Form>
        </AppLayout>
    );
}
