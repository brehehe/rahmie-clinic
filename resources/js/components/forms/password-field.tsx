import { useState } from 'react';
import { FormField } from '@/components/forms/form-field';
import { Icon, type IconName } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';

interface PasswordFieldProps {
    id?: string;
    name: string;
    label: string;
    value: string;
    onChange: (value: string) => void;
    placeholder?: string;
    autoComplete?: string;
    required?: boolean;
    disabled?: boolean;
    error?: string;
    leftIcon?: IconName;
}

export function PasswordField({
    id,
    name,
    label,
    value,
    onChange,
    placeholder,
    autoComplete = 'current-password',
    required,
    disabled,
    error,
    leftIcon,
}: PasswordFieldProps) {
    const [visible, setVisible] = useState(false);
    const fieldId = id ?? name;

    return (
        <FormField id={fieldId} label={label} required={required} error={error}>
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
                    type={visible ? 'text' : 'password'}
                    value={value}
                    onChange={(e) => onChange(e.target.value)}
                    placeholder={placeholder}
                    autoComplete={autoComplete}
                    required={required}
                    disabled={disabled}
                    hasError={Boolean(error)}
                    aria-describedby={error ? `${fieldId}-error` : undefined}
                    className={leftIcon ? 'pr-11 pl-10' : 'pr-11'}
                />
                <button
                    type="button"
                    onClick={() => setVisible((v) => !v)}
                    aria-label={visible ? 'Sembunyikan password' : 'Tampilkan password'}
                    className="absolute inset-y-0 right-0 flex min-w-11 items-center justify-center text-[var(--color-text-muted)] hover:text-[var(--color-text)]"
                >
                    <Icon name={visible ? 'eye-off' : 'eye'} size={18} />
                </button>
            </div>
        </FormField>
    );
}
