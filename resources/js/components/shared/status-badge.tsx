import { Badge, type BadgeTone } from '@/components/ui/badge';
import { Icon, type IconName } from '@/components/ui/icon';

interface StatusBadgeProps {
    label: string;
    tone?: BadgeTone;
    icon?: IconName;
}

const defaultIconByTone: Record<BadgeTone, IconName> = {
    neutral: 'info',
    primary: 'info',
    success: 'check-circle',
    warning: 'alert-triangle',
    danger: 'alert-triangle',
    info: 'info',
    treatment: 'sparkles',
};

export function StatusBadge({ label, tone = 'neutral', icon }: StatusBadgeProps) {
    return (
        <Badge tone={tone}>
            <Icon name={icon ?? defaultIconByTone[tone]} size={14} />
            <span>{label}</span>
        </Badge>
    );
}
