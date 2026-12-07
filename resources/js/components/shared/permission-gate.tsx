import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { SharedProps } from '@/types';

interface PermissionGateProps {
    permission: string;
    fallback?: ReactNode;
    children: ReactNode;
}

export function PermissionGate({ permission, fallback = null, children }: PermissionGateProps) {
    const { auth } = usePage<SharedProps>().props;
    const allowed = auth?.permissions?.includes(permission) ?? false;

    return <>{allowed ? children : fallback}</>;
}
