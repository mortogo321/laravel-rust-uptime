import { Button, Heading, Modal, Separator, Text } from '@fluxui-dev/react';
import { TrashIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import { MonitorFields } from '@/components/MonitorFields';
import AppLayout from '@/layouts/AppLayout';
import type { Monitor } from '@/types/models';

export default function Edit({ monitor }: { monitor: Monitor }) {
    return (
        <AppLayout>
            <Head title={`Edit ${monitor.name}`} />

            <Heading size="xl" level={1} className="mb-6">
                Edit monitor
            </Heading>

            <Form action={`/monitors/${monitor.id}`} method="put" className="flex max-w-2xl flex-col gap-6">
                <MonitorFields monitor={monitor} />

                <div className="flex gap-2">
                    <Button type="submit" variant="primary">
                        Save changes
                    </Button>
                    <Button href={`/monitors/${monitor.id}`} variant="ghost">
                        Cancel
                    </Button>
                </div>
            </Form>

            <Separator variant="subtle" className="my-10 max-w-2xl" />

            <Heading size="lg" level={2}>
                Delete monitor
            </Heading>
            <Text className="mt-1 mb-4">Removes the monitor along with its check history and incidents.</Text>
            <Modal.Trigger name="delete-monitor">
                <Button variant="danger" icon={TrashIcon}>
                    Delete monitor
                </Button>
            </Modal.Trigger>

            <Modal name="delete-monitor" className="md:w-96">
                <div className="flex flex-col gap-6">
                    <div>
                        <Heading size="lg">Delete {monitor.name}?</Heading>
                        <Text className="mt-2">Its checks and incidents are deleted too. This can't be undone.</Text>
                    </div>
                    <div className="flex justify-end gap-2">
                        <Modal.Close>
                            <Button variant="ghost">Cancel</Button>
                        </Modal.Close>
                        <Button href={`/monitors/${monitor.id}`} method="delete" variant="danger">
                            Delete
                        </Button>
                    </div>
                </div>
            </Modal>
        </AppLayout>
    );
}
