import { Card, Heading, Text } from '@fluxui-dev/react';
import type { ReactNode } from 'react';

export function Stat({ label, value, className }: { label: string; value: ReactNode; className?: string }) {
    return (
        <Card size="sm">
            <Text className="mb-1">{label}</Text>
            <Heading size="xl" className={className}>
                {value}
            </Heading>
        </Card>
    );
}
