export interface BranchSummary {
    id: string;
    code: string;
    name: string;
    office_type: string;
}

export interface AuthUser {
    id: string;
    name: string;
    username: string;
    email: string;
    company_id: string | null;
    default_branch_id: string | null;
    is_active: boolean;
}

export interface SharedProps {
    name: string;
    status: string | null;
    auth: {
        user: AuthUser | null;
        activeBranchId: string | null;
        branches: BranchSummary[];
        permissions: string[];
        roles?: string[];
    };
    [key: string]: unknown;
}
