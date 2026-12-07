import { Button } from '@/components/ui/button';

interface FormActionsProps {
    submitLabel: string;
    submitting?: boolean;
    disabled?: boolean;
    onCancel?: () => void;
    cancelLabel?: string;
}

export function FormActions({
    submitLabel,
    submitting = false,
    disabled = false,
    onCancel,
    cancelLabel = 'Batal',
}: FormActionsProps) {
    return (
        <div className="flex flex-col-reverse gap-3 pt-2 sm:flex-row sm:justify-end">
            {onCancel && (
                <Button type="button" variant="outline" onClick={onCancel} disabled={submitting}>
                    {cancelLabel}
                </Button>
            )}
            <Button type="submit" loading={submitting} disabled={disabled}>
                {submitLabel}
            </Button>
        </div>
    );
}
