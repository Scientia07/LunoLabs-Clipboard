import React, { useState, useEffect, useRef } from 'react';
import { useSearch } from '../../hooks/useSearch';
import './SearchBar.css';

interface SearchBarProps {
  onSearch: (query: string) => void;
}

export const SearchBar: React.FC<SearchBarProps> = ({ onSearch }) => {
  const [query, setQuery] = useState('');
  const [showSuggestions, setShowSuggestions] = useState(false);
  const { suggestions, searchHistory, search } = useSearch();
  const searchRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (searchRef.current && !searchRef.current.contains(event.target as Node)) {
        setShowSuggestions(false);
      }
    };

    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const value = e.target.value;
    setQuery(value);

    if (value.length > 1) {
      search(value);
      setShowSuggestions(true);
    } else {
      setShowSuggestions(false);
    }
  };

  const handleSearch = (searchQuery: string = query) => {
    onSearch(searchQuery);
    setShowSuggestions(false);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleSearch();
    } else if (e.key === 'Escape') {
      setShowSuggestions(false);
    }
  };

  const handleSuggestionClick = (suggestion: string) => {
    setQuery(suggestion);
    handleSearch(suggestion);
  };

  return (
    <div className="search-bar" ref={searchRef}>
      <div className="search-input-wrapper">
        <input
          type="text"
          className="search-input"
          placeholder="Search commands... (Ctrl+K)"
          value={query}
          onChange={handleInputChange}
          onKeyDown={handleKeyDown}
          onFocus={() => query.length > 1 && setShowSuggestions(true)}
        />
        <button
          className="search-button"
          onClick={() => handleSearch()}
          aria-label="Search"
        >
          🔍
        </button>
      </div>

      {showSuggestions && (suggestions.length > 0 || searchHistory.length > 0) && (
        <div className="search-suggestions">
          {suggestions.length > 0 && (
            <div className="suggestions-section">
              <h4>Suggestions</h4>
              {suggestions.map((suggestion, index) => (
                <button
                  key={index}
                  className="suggestion-item"
                  onClick={() => handleSuggestionClick(suggestion)}
                >
                  {suggestion}
                </button>
              ))}
            </div>
          )}

          {searchHistory.length > 0 && (
            <div className="suggestions-section">
              <h4>Recent Searches</h4>
              {searchHistory.slice(0, 5).map((item, index) => (
                <button
                  key={index}
                  className="suggestion-item history"
                  onClick={() => handleSuggestionClick(item)}
                >
                  🕐 {item}
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
};