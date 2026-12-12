import { about, hasValue, organizations } from '../data/content';

const SITE_URL = 'https://navjotschahal.github.io/';

/**
 * schema.org `Person` data, so search engines can connect this site with the
 * owner's other profiles (`sameAs`: GitHub, LinkedIn, Scholar, ORCID, …).
 */
const PersonSchema: React.FC = () => {
  const data = {
    '@context': 'https://schema.org',
    '@type': 'Person',
    name: about.name,
    url: SITE_URL,
    jobTitle: about.title,
    description: about.tagline,
    image: hasValue(about.avatar) ? new URL(about.avatar, SITE_URL).href : undefined,
    address: hasValue(about.location)
      ? { '@type': 'PostalAddress', addressLocality: about.location }
      : undefined,
    alumniOf: [
      { '@type': 'CollegeOrUniversity', name: 'University of Pennsylvania' },
      { '@type': 'CollegeOrUniversity', name: 'Kurukshetra University' },
    ],
    affiliation: organizations.map((org) => ({
      '@type': 'ResearchOrganization',
      name: org.name,
      url: org.url,
      description: org.description,
      parentOrganization: org.parent ? { '@type': 'CollegeOrUniversity', name: org.parent } : undefined,
    })),
    knowsAbout: about.interests,
    sameAs: about.social.map((s) => s.url).filter((url) => /^https?:\/\//.test(url)),
  };

  // Escape "<" so profile text can never close the <script> element.
  const json = JSON.stringify(data).replace(/</g, '\\u003c');
  return <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: json }} />;
};

export default PersonSchema;
