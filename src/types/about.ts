/**
 * Icon keys understood by `SocialIcon`. Add a link to about.json with one of
 * these to get the matching icon, e.g. `{ "platform": "Google Scholar",
 * "url": "https://scholar.google.com/citations?user=…", "icon": "scholar" }`.
 */
export type SocialIconKey =
  | 'github'
  | 'linkedin'
  | 'scholar'
  | 'orcid'
  | 'researchgate'
  | 'semanticscholar'
  | 'twitter'
  | 'email'
  | 'website';

export interface SocialLinkType {
  platform: string;
  url: string;
  icon: SocialIconKey | string;
}

export interface AboutType {
  name: string;
  title: string;
  tagline: string;
  bio: string;
  avatar?: string;
  email?: string;
  phone?: string;
  location?: string;
  resumeUrl?: string;
  /** Optional second, longer resume. The toggle only appears when set. */
  comprehensiveResumeUrl?: string;
  backgroundImage?: string;
  /** Short research-interest labels shown under the hero. */
  interests?: string[];
  social: SocialLinkType[];
}
