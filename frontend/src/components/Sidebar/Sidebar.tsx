import React, { useState } from 'react';
import { CheatsheetList } from './CheatsheetList';
import { CategoryFilter } from './CategoryFilter';
import { Cheatsheet } from '../../types';
import './Sidebar.css';

interface SidebarProps {
  cheatsheets: Cheatsheet[];
  favorites: string[];
  selectedId: string | null;
  onSelect: (id: string) => void;
  position: 'left' | 'right';
  width: number;
}

export const Sidebar: React.FC<SidebarProps> = ({
  cheatsheets,
  favorites,
  selectedId,
  onSelect,
  position,
  width,
}) => {
  const [selectedCategory, setSelectedCategory] = useState<string | null>(null);
  const [showFavoritesOnly, setShowFavoritesOnly] = useState(false);

  const categories = Array.from(
    new Set(cheatsheets.map(cs => cs.category).filter(Boolean))
  );

  const filteredCheatsheets = cheatsheets.filter(cs => {
    if (showFavoritesOnly && !favorites.includes(cs.id)) {
      return false;
    }
    if (selectedCategory && cs.category !== selectedCategory) {
      return false;
    }
    return true;
  });

  const favoriteCheatsheets = cheatsheets.filter(cs =>
    favorites.includes(cs.id)
  );

  return (
    <aside
      className={`sidebar sidebar-${position}`}
      style={{ width: `${width}px` }}
    >
      <div className="sidebar-header">
        <h3>Cheatsheets</h3>
        <button
          className={`favorites-toggle ${showFavoritesOnly ? 'active' : ''}`}
          onClick={() => setShowFavoritesOnly(!showFavoritesOnly)}
          aria-label="Toggle favorites"
        >
          ⭐
        </button>
      </div>

      <CategoryFilter
        categories={categories}
        selected={selectedCategory}
        onSelect={setSelectedCategory}
      />

      {showFavoritesOnly && favoriteCheatsheets.length === 0 ? (
        <div className="empty-state">
          <p>No favorite cheatsheets yet</p>
          <p className="hint">Click the star icon to add favorites</p>
        </div>
      ) : (
        <CheatsheetList
          cheatsheets={filteredCheatsheets}
          favorites={favorites}
          selectedId={selectedId}
          onSelect={onSelect}
        />
      )}

      <div className="sidebar-footer">
        <button className="add-button" aria-label="Add cheatsheet">
          + New Cheatsheet
        </button>
      </div>
    </aside>
  );
};