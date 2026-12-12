import { useState } from 'react';
import { SearchIcon } from './Icons';
import './FilterBar.css';

interface FilterBarProps {
  label: string;
  query: string;
  onQueryChange: (value: string) => void;
  tags: [string, number][];
  activeTags: string[];
  onToggleTag: (tag: string) => void;
  /** Optional single-choice facet (e.g. project status). */
  facets?: string[];
  activeFacet?: string;
  onFacetChange?: (value: string) => void;
  resultCount: number;
  totalCount: number;
  isFiltered: boolean;
  onClear: () => void;
}

const COLLAPSED_TAGS = 14;

const FilterBar: React.FC<FilterBarProps> = ({
  label,
  query,
  onQueryChange,
  tags,
  activeTags,
  onToggleTag,
  facets,
  activeFacet = '',
  onFacetChange,
  resultCount,
  totalCount,
  isFiltered,
  onClear,
}) => {
  const [showAllTags, setShowAllTags] = useState(false);
  // Selected tags always stay visible, even when the list is collapsed.
  const visibleTags = showAllTags
    ? tags
    : tags.filter(([tag], i) => i < COLLAPSED_TAGS || activeTags.includes(tag));

  return (
    <div className="filter-bar" role="search" aria-label={`Filter ${label}`}>
      <div className="filter-row">
        <label className="filter-search">
          <SearchIcon size={16} />
          <span className="visually-hidden">Search {label}</span>
          <input
            type="search"
            value={query}
            placeholder={`Search ${label}…`}
            onChange={(event) => onQueryChange(event.target.value)}
          />
        </label>
        {facets && onFacetChange && (
          <div className="filter-facets" role="group" aria-label="Status">
            {['', ...facets].map((facet) => (
              <button
                key={facet || 'all'}
                type="button"
                className={`chip ${activeFacet === facet ? 'active' : ''}`}
                aria-pressed={activeFacet === facet}
                onClick={() => onFacetChange(facet)}
              >
                {facet || 'All'}
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="filter-tags" role="group" aria-label="Tags">
        {visibleTags.map(([tag, count]) => (
          <button
            key={tag}
            type="button"
            className={`chip chip-tag ${activeTags.includes(tag) ? 'active' : ''}`}
            aria-pressed={activeTags.includes(tag)}
            onClick={() => onToggleTag(tag)}
          >
            {tag}
            <span className="chip-count">{count}</span>
          </button>
        ))}
        {tags.length > COLLAPSED_TAGS && (
          <button type="button" className="chip chip-more" onClick={() => setShowAllTags((v) => !v)}>
            {showAllTags ? 'Fewer tags' : `+${tags.length - COLLAPSED_TAGS} more`}
          </button>
        )}
      </div>

      <p className="filter-status" aria-live="polite">
        Showing {resultCount} of {totalCount}
        {isFiltered && (
          <button type="button" className="filter-clear" onClick={onClear}>
            Clear filters
          </button>
        )}
      </p>
    </div>
  );
};

export default FilterBar;
