import React from 'react';

interface CheatsheetHeaderProps {
  name: string;
  description?: string;
  category?: string;
  source: string;
  lastUpdated: string;
}

export const CheatsheetHeader: React.FC<CheatsheetHeaderProps> = ({
  name,
  description,
  category,
  source,
  lastUpdated,
}) => {
  const formatDate = (dateString: string) => {
    const date = new Date(dateString);
    return date.toLocaleDateString('en-US', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    });
  };

  return (
    <div className="cheatsheet-header">
      <h2 className="cheatsheet-title">{name}</h2>
      {description && (
        <p className="cheatsheet-description">{description}</p>
      )}
      <div className="cheatsheet-meta">
        {category && (
          <span className="meta-item">
            <span className="meta-label">Category:</span> {category}
          </span>
        )}
        <span className="meta-item">
          <span className="meta-label">Source:</span> {source}
        </span>
        <span className="meta-item">
          <span className="meta-label">Updated:</span> {formatDate(lastUpdated)}
        </span>
      </div>
    </div>
  );
};