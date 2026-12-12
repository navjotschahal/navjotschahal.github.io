import { useCallback, useMemo } from 'react';
import { useSearchParams } from 'react-router';

interface FilterOptions<T> {
  /** Text the search box matches against. */
  text: (item: T) => string;
  tags: (item: T) => string[];
  /** Optional single-choice facet, e.g. project status. */
  facet?: (item: T) => string;
}

/**
 * Text search + tag filter + optional facet, stored in the URL
 * (`?q=…&tag=ROS2&tag=C%2B%2B&status=Completed`) so filtered views can be
 * shared and survive reloads. Tags combine with AND.
 */
export function useContentFilter<T>(items: T[], options: FilterOptions<T>) {
  const [params, setParams] = useSearchParams();
  const query = params.get('q') ?? '';
  const activeTags = useMemo(() => params.getAll('tag'), [params]);
  const facet = params.get('status') ?? '';

  const update = useCallback(
    (mutate: (next: URLSearchParams) => void) => {
      setParams(
        (current) => {
          const next = new URLSearchParams(current);
          mutate(next);
          return next;
        },
        { replace: true, preventScrollReset: true },
      );
    },
    [setParams],
  );

  const setQuery = useCallback(
    (value: string) =>
      update((next) => {
        if (value) next.set('q', value);
        else next.delete('q');
      }),
    [update],
  );

  const toggleTag = useCallback(
    (tag: string) =>
      update((next) => {
        const tags = next.getAll('tag');
        next.delete('tag');
        const updated = tags.includes(tag) ? tags.filter((t) => t !== tag) : [...tags, tag];
        updated.forEach((t) => next.append('tag', t));
      }),
    [update],
  );

  const setFacet = useCallback(
    (value: string) =>
      update((next) => {
        if (value) next.set('status', value);
        else next.delete('status');
      }),
    [update],
  );

  const clear = useCallback(
    () =>
      update((next) => {
        next.delete('q');
        next.delete('tag');
        next.delete('status');
      }),
    [update],
  );

  const { text, tags, facet: facetOf } = options;
  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return items.filter((item) => {
      if (facet && facetOf && facetOf(item) !== facet) return false;
      const itemTags = tags(item);
      if (!activeTags.every((t) => itemTags.includes(t))) return false;
      if (!needle) return true;
      return `${text(item)} ${itemTags.join(' ')}`.toLowerCase().includes(needle);
    });
  }, [items, query, activeTags, facet, text, tags, facetOf]);

  const isFiltered = query !== '' || activeTags.length > 0 || facet !== '';

  return { query, setQuery, activeTags, toggleTag, facet, setFacet, clear, filtered, isFiltered };
}
