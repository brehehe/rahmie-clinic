import { FormField } from '@/components/forms/form-field';
import { Icon, type IconName } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';

interface TextFieldProps {
    id?: string;
    name: string;
    label: string;
    value: string;
    onChange: (value: string) => void;
    placeholder?: string;
    autoComplete?: string;
    autoFocus?: boolean;
    required?: boolean;
    disabled?: boolean;
    hint?: string;
    error?: string;
    type?: 'text' | 'email' | 'tel';
    leftIcon?: IconName;
}

export function TextField({
    id,
    name,
    label,
    value,
    onChange,
    placeholder,
    autoComplete,
    autoFocus,
    required,
    disabled,
    hint,
    error,
    type = 'text',
    leftIcon,
}: TextFieldProps) {
    const fieldId = id ?? name;
    const describedBy = error ? `${fieldId}-error` : hint ? `${fieldId}-hint` : undefined;

    return (
        <FormField id={fieldId} label={label} required={required} hint={hint} error={error}>
            <div className="relative">
                {leftIcon && (
                    <Icon
                        name={leftIcon}
                        size={16}
                        className="pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-[var(--color-text-muted)]"
                    />
                )}
                <Input
                    id={fieldId}
                    name={name}
                    type={type}
                    value={value}
                    onChange={(e) => onChange(e.target.value)}
                    placeholder={placeholder}
                    autoComplete={autoComplete}
                    autoFocus={autoFocus}
                    required={required}
                    disabled={disabled}
                    hasError={Boolean(error)}
                    aria-describedby={describedBy}
                    className={leftIcon ? 'pl-10' : undefined}
                />
            </div>
        </FormField>
    );
}
