import React, { useState } from 'react';
import { Command } from '../../types';
import './CommandCard.css';

interface CommandCardProps {
  command: Command;
  onCopy: () => void;
}

export const CommandCard: React.FC<CommandCardProps> = ({
  command,
  onCopy,
}) => {
  const [copied, setCopied] = useState(false);
  const [showDetails, setShowDetails] = useState(false);

  const handleCopy = () => {
    onCopy();
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="command-card">
      <div className="command-header">
        <h4 className="command-name">{command.name}</h4>
        {command.usageCount > 0 && (
          <span className="usage-badge" title="Times used">
            {command.usageCount}
          </span>
        )}
      </div>

      <p className="command-description">{command.description}</p>

      <div className="command-code-wrapper">
        <code className="command-code">{command.command}</code>
        <button
          className={`copy-button ${copied ? 'copied' : ''}`}
          onClick={handleCopy}
          aria-label={copied ? 'Copied!' : 'Copy command'}
        >
          {copied ? '✓' : '📋'}
        </button>
      </div>

      {command.parameters && command.parameters.length > 0 && (
        <button
          className="details-toggle"
          onClick={() => setShowDetails(!showDetails)}
        >
          {showDetails ? 'Hide' : 'Show'} Parameters
        </button>
      )}

      {showDetails && command.parameters && (
        <div className="command-parameters">
          <h5>Parameters:</h5>
          <ul>
            {command.parameters.map((param, index) => (
              <li key={index}>
                <code>{param.name}</code>
                {param.required && <span className="required">*</span>}
                : {param.description}
              </li>
            ))}
          </ul>
        </div>
      )}

      {command.examples && command.examples.length > 0 && showDetails && (
        <div className="command-examples">
          <h5>Examples:</h5>
          {command.examples.map((example, index) => (
            <div key={index} className="example">
              <code>{example}</code>
            </div>
          ))}
        </div>
      )}

      {command.tags && command.tags.length > 0 && (
        <div className="command-tags">
          {command.tags.map(tag => (
            <span key={tag} className="tag">
              {tag}
            </span>
          ))}
        </div>
      )}
    </div>
  );
};