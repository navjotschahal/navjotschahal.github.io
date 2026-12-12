export interface NewsItemType {
  /** `YYYY-MM` or `YYYY-MM-DD`. Newest items are shown first. */
  date: string;
  text: string;
  /** Optional in-site route (`/projects`) or external URL. */
  link?: string;
}
