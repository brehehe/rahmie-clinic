import type { ReactNode } from 'react';
import { Label } from '@/components/ui/label';
import { translateValidationMessage } from '@/lib/validation-id';

interface FormFieldProps {
    id: string;
    label: string;
    required?: boolean;
    hint?: string;
    error?: string;
    children: ReactNode;
}

export function FormField({ id, label, required, hint, error, children }: FormFieldProps) {
    return (
        <div className="flex flex-col gap-1.5">
            <Label htmlFor={id} required={required}>
                {label}
            </Label>
            {children}
            {hint && !error && (
                <p id={`${id}-hint`} className="text-xs text-[var(--color-text-muted)]">
                    {hint}
                </p>
            )}
            {error && (
                <p id={`${id}-error`} role="alert" className="text-xs font-medium text-[var(--color-danger)]">
                    {translateValidationMessage(error)}
                </p>
            )}
        </div>
    );
}
