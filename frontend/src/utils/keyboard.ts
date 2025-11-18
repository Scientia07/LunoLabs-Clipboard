type KeyboardHandler = (event: KeyboardEvent) => void;

const shortcuts: Record<string, KeyboardHandler> = {};

export const setupKeyboardShortcuts = () => {
  const handleKeyDown = (event: KeyboardEvent) => {
    const key = getShortcutKey(event);

    if (shortcuts[key]) {
      event.preventDefault();
      shortcuts[key](event);
    }
  };

  document.addEventListener('keydown', handleKeyDown);

  // Register default shortcuts
  registerShortcut('ctrl+k', () => {
    const searchInput = document.querySelector('.search-input') as HTMLInputElement;
    if (searchInput) {
      searchInput.focus();
    }
  });

  registerShortcut('ctrl+,', () => {
    const settingsButton = document.querySelector('.settings-button') as HTMLButtonElement;
    if (settingsButton) {
      settingsButton.click();
    }
  });

  registerShortcut('ctrl+n', () => {
    const addButton = document.querySelector('.add-button') as HTMLButtonElement;
    if (addButton) {
      addButton.click();
    }
  });

  registerShortcut('ctrl+f', () => {
    const favoritesToggle = document.querySelector('.favorites-toggle') as HTMLButtonElement;
    if (favoritesToggle) {
      favoritesToggle.click();
    }
  });

  registerShortcut('escape', () => {
    const activeElement = document.activeElement as HTMLElement;
    if (activeElement) {
      activeElement.blur();
    }
  });

  // Return cleanup function
  return () => {
    document.removeEventListener('keydown', handleKeyDown);
  };
};

export const registerShortcut = (key: string, handler: KeyboardHandler) => {
  shortcuts[key.toLowerCase()] = handler;
};

export const unregisterShortcut = (key: string) => {
  delete shortcuts[key.toLowerCase()];
};

const getShortcutKey = (event: KeyboardEvent): string => {
  const parts = [];

  if (event.ctrlKey || event.metaKey) parts.push('ctrl');
  if (event.altKey) parts.push('alt');
  if (event.shiftKey) parts.push('shift');

  const key = event.key.toLowerCase();
  if (!['control', 'alt', 'shift', 'meta'].includes(key)) {
    parts.push(key);
  }

  return parts.join('+');
};