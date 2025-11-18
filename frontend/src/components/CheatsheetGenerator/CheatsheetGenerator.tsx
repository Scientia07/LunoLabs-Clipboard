import React, { useState } from 'react';
import { apiClient } from '../../services/api';
import './CheatsheetGenerator.css';

interface CheatsheetGeneratorProps {
  onGenerated: () => void;
}

export const CheatsheetGenerator: React.FC<CheatsheetGeneratorProps> = ({ onGenerated }) => {
  const [application, setApplication] = useState('');
  const [customInstructions, setCustomInstructions] = useState('');
  const [generating, setGenerating] = useState(false);
  const [error, setError] = useState('');

  const handleGenerate = async () => {
    if (!application) {
      setError('Please enter an application name');
      return;
    }

    setGenerating(true);
    setError('');

    try {
      const result = await apiClient.generateCheatsheet(
        application,
        customInstructions || undefined
      );

      if (result.success) {
        // Create the cheatsheet from the generated data
        await apiClient.createCheatsheet(result.cheatsheet);
        onGenerated();
        setApplication('');
        setCustomInstructions('');
      } else {
        setError(result.error || 'Generation failed');
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to generate cheatsheet');
    } finally {
      setGenerating(false);
    }
  };

  return (
    <div className="cheatsheet-generator">
      <h3>Generate Cheatsheet with AI</h3>

      <div className="form-group">
        <label htmlFor="application">Application Name</label>
        <input
          id="application"
          type="text"
          placeholder="e.g., Git, Docker, VS Code"
          value={application}
          onChange={(e) => setApplication(e.target.value)}
          disabled={generating}
        />
      </div>

      <div className="form-group">
        <label htmlFor="instructions">Custom Instructions (Optional)</label>
        <textarea
          id="instructions"
          placeholder="Any specific commands or areas to focus on..."
          value={customInstructions}
          onChange={(e) => setCustomInstructions(e.target.value)}
          disabled={generating}
          rows={4}
        />
      </div>

      {error && (
        <div className="error-message">
          {error}
        </div>
      )}

      <button
        className="generate-button"
        onClick={handleGenerate}
        disabled={generating || !application}
      >
        {generating ? (
          <>
            <span className="spinner">⏳</span> Generating...
          </>
        ) : (
          <>
            ✨ Generate Cheatsheet
          </>
        )}
      </button>

      <p className="hint">
        Requires OpenAI API key to be configured in Settings
      </p>
    </div>
  );
};