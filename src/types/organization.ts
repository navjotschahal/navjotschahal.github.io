/** A lab, school or company that is linked wherever its name appears. */
export interface OrganizationType {
  /** Official name (used in structured data for search engines). */
  name: string;
  url: string;
  description?: string;
  /** Parent institution, e.g. "University of Pennsylvania". */
  parent?: string;
  /** Spellings to link in text. Longer phrases win over shorter ones. */
  aliases: string[];
}
