export type LinkItem = {
    id: number;
    slug: string;
    url: string;
    short_url: string;
    clicks_count: number;
    created_at: string;
};

export type PaginatedLinks = {
    data: LinkItem[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
};

export type EditableLink = Pick<LinkItem, 'id' | 'slug' | 'url' | 'short_url'>;

export type DailyClicks = { date: string; clicks: number };

export type ReferrerClicks = { host: string | null; clicks: number };
