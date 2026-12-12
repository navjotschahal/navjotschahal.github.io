/**
 * Typed access to the site's content. Pages import from here rather than
 * from the raw JSON, so every page shares the same types and helpers.
 */
import aboutJson from './about.json';
import experienceJson from './experience.json';
import newsJson from './news.json';
import organizationsJson from './organizations.json';
import projectsJson from './projects.json';
import researchJson from './research.json';
import type { AboutType } from '../types/about';
import type { ExperienceType } from '../types/experience';
import type { NewsItemType } from '../types/news';
import type { OrganizationType } from '../types/organization';
import type { ProjectType } from '../types/project';
import type { ResearchType } from '../types/research';

export const about = aboutJson as AboutType;
export const research = researchJson as ResearchType[];
export const projects = projectsJson as ProjectType[];
export const experience = experienceJson as ExperienceType[];
export const organizations = organizationsJson as OrganizationType[];
export const news = [...(newsJson as NewsItemType[])].sort((a, b) => b.date.localeCompare(a.date));

/**
 * The old JSON uses "#" and "-" as "nothing here" placeholders. Treat them,
 * and blank strings, as missing so no dead links or "📞 -" are rendered.
 */
export function hasValue(value: string | undefined | null): value is string {
  if (!value) return false;
  const v = value.trim();
  return v !== '' && v !== '#' && v !== '-';
}

export function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .map((w) => w[0])
    .join('');
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** Parses "Jan 2026" (as used in experience.json) or "2026-01". */
export function parseMonth(value: string): Date | null {
  const v = value.trim();
  const named = /^([A-Za-z]{3})[a-z]*\s+(\d{4})$/.exec(v);
  if (named) {
    const month = MONTHS.findIndex((m) => m.toLowerCase() === named[1].toLowerCase());
    return month >= 0 ? new Date(Number(named[2]), month, 1) : null;
  }
  const iso = /^(\d{4})-(\d{2})(?:-(\d{2}))?$/.exec(v);
  if (iso) return new Date(Number(iso[1]), Number(iso[2]) - 1, Number(iso[3] ?? 1));
  return null;
}

/** "1 yr 3 mos" between two months, inclusive; "Present" means now. */
export function duration(start: string, end: string, now: Date = new Date()): string | null {
  const from = parseMonth(start);
  const to = /present|current/i.test(end) ? now : parseMonth(end);
  if (!from || !to || to < from) return null;
  const months = (to.getFullYear() - from.getFullYear()) * 12 + (to.getMonth() - from.getMonth()) + 1;
  const years = Math.floor(months / 12);
  const rest = months % 12;
  const parts = [];
  if (years > 0) parts.push(`${years} yr${years > 1 ? 's' : ''}`);
  if (rest > 0) parts.push(`${rest} mo${rest > 1 ? 's' : ''}`);
  return parts.join(' ') || '1 mo';
}

/** "Jan 2026" for a `YYYY-MM[-DD]` news date. */
export function formatNewsDate(date: string): string {
  const d = parseMonth(date);
  return d ? `${MONTHS[d.getMonth()]} ${d.getFullYear()}` : date;
}

/** Every distinct tag in `items`, most used first. */
export function tagCounts<T>(items: T[], tagsOf: (item: T) => string[]): [string, number][] {
  const counts = new Map<string, number>();
  for (const item of items) {
    for (const tag of tagsOf(item)) counts.set(tag, (counts.get(tag) ?? 0) + 1);
  }
  return [...counts.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
}

export const projectStatusOrder = ['In Progress', 'Completed', 'Archived'];

/** CSS class for a status label, e.g. "In Progress" -> "status-in-progress". */
export const statusClass = (status: string) => `status-${status.toLowerCase().replace(/\s+/g, '-')}`;
