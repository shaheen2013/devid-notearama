// Notebook Modal functionality
class NotebookModal {
  constructor() {
    this.modal = document.getElementById('notebook-modal');
    this.closeBtn = document.getElementById('modal-close');
    this.notesList = document.getElementById('notes-list');
    this.noteContent = document.getElementById('note-content');
    this.currentNotebookId = null;
    this.currentNotes = [];
    this.currentNote = null;
    this.userNotebookRating = null;
    this.userNoteRatings = new Map();
    this.viewedNotes = new Set(); // Track which notes have been viewed in this modal session
    
    this.init();
  }
  
  init() {
    // Add event listeners for modal triggers
    document.addEventListener('click', (e) => {
      if (e.target.classList.contains('modal-trigger')) {
        e.preventDefault();
        const notebookId = e.target.getAttribute('data-notebook-id');
        this.openModal(notebookId);
      }
    });
    
    // Close modal events
    this.closeBtn.addEventListener('click', () => this.closeModal());
    this.modal.addEventListener('click', (e) => {
      if (e.target === this.modal) {
        this.closeModal();
      }
    });
    
    // Escape key to close modal
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && this.modal.classList.contains('active')) {
        this.closeModal();
      }
    });
    
    // Add event listener for rating clicks
    document.addEventListener('click', (e) => {
      if (e.target.classList.contains('user-rating') && e.target.classList.contains('clickable')) {
        e.preventDefault();
        e.stopPropagation();
        const type = e.target.getAttribute('data-type');
        const id = e.target.getAttribute('data-id');
        this.openRatingDialog(type, id, e.target);
      }
    });
  }
  
  async openModal(notebookId) {
    this.currentNotebookId = notebookId;
    this.modal.classList.add('active');
    document.body.style.overflow = 'hidden';
    
    // Clear viewed notes for this modal session
    this.viewedNotes.clear();
    
    try {
      // Increment notebook view count
      await this.incrementNotebookViews(notebookId);
      
      // Update the view count in the featured page tile
      this.updateFeaturedTileViewCount(notebookId);
      
      // Load notebook data
      await this.loadNotebookData(notebookId);
    } catch (error) {
      console.error('Error loading notebook data:', error);
      this.showError('Failed to load notebook data');
    }
  }
  
  closeModal() {
    this.modal.classList.remove('active');
    document.body.style.overflow = '';
    this.clearModalContent();
  }
  
  async loadNotebookData(notebookId) {
    this.showLoading();
    
    try {
      const response = await fetch(`/api/notebook/${notebookId}`, {
        method: 'GET',
        headers: {
          'Content-Type': 'application/json',
        },
      });
      
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      
      const data = await response.json();
      await this.populateModal(data);
    } catch (error) {
      console.error('Error fetching notebook data:', error);
      this.showError('Failed to load notebook data');
    }
  }
  
  async populateModal(data) {
    // Debug: Log the received data
    console.log('Modal data received:', data);
    console.log('Notebook rating:', data.notebook.rating);
    console.log('Notebook rating_formatted:', data.notebook.rating_formatted);
    console.log('User notebook rating:', data.user_notebook_rating);
    console.log('User note ratings:', data.user_note_ratings);
    console.log('Notes data:', data.notes);
    
    // Store user ratings
    this.userNotebookRating = data.user_notebook_rating;
    this.userNoteRatings = new Map(Object.entries(data.user_note_ratings || {}));
    
    // Update modal title and metadata
    document.getElementById('modal-notebook-title').textContent = data.notebook.title || 'Untitled Notebook';
    
    const categoryEl = document.getElementById('modal-category');
    const notesCountEl = document.getElementById('modal-notes-count');
    const viewsEl = document.getElementById('modal-views');
    const ratingEl = document.getElementById('modal-rating');
    
    categoryEl.textContent = data.current_category || 'Unknown Category';
    notesCountEl.textContent = `${data.notebook.total_notes || 0} notes`;
    viewsEl.textContent = `${data.notebook.views || 0} views`;
    
    // Display overall rating
    if (data.notebook.rating_formatted && data.notebook.rating_formatted !== '') {
      ratingEl.innerHTML = `
        <span class="overall-rating">★ ${data.notebook.rating_formatted}</span>
        ${data.user_notebook_rating ? `<span class="user-rating clickable" data-type="notebook" data-id="${data.notebook.id}">Your: ${data.user_notebook_rating.toFixed(1)}</span>` : '<span class="user-rating clickable" data-type="notebook" data-id="' + data.notebook.id + '">Rate this</span>'}
      `;
    } else {
      ratingEl.innerHTML = `
        <span class="overall-rating">No rating</span>
        <span class="user-rating clickable" data-type="notebook" data-id="${data.notebook.id}">Rate this</span>
      `;
    }
    
    // Store notes data
    this.currentNotes = data.notes || [];
    this.currentNote = data.note_to_render || null;
    
    // Populate notes list
    this.populateNotesList();
    
    // Show first note content and increment its view count
    if (this.currentNote) {
      this.showNoteContent(this.currentNote);
      // Increment view count for the initially displayed note
      await this.incrementInitialNoteView(this.currentNote);
    } else if (this.currentNotes.length > 0) {
      this.showNoteContent(this.currentNotes[0]);
      // Increment view count for the initially displayed note
      await this.incrementInitialNoteView(this.currentNotes[0]);
    } else {
      this.showEmptyState();
    }
  }
  
  populateNotesList() {
    this.notesList.innerHTML = '';
    
    if (this.currentNotes.length === 0) {
      this.notesList.innerHTML = '<div class="empty-state"><p>No notes available</p></div>';
      return;
    }
    
    this.currentNotes.forEach((note, index) => {
      const noteItem = document.createElement('div');
      noteItem.className = 'note-item';
      noteItem.setAttribute('data-note-id', note.id);
      if (this.currentNote && note.id === this.currentNote.id) {
        noteItem.classList.add('active');
      } else if (!this.currentNote && index === 0) {
        noteItem.classList.add('active');
      }
      
      // Format views and rating
      const viewsText = note.views ? `${note.views} views` : '0 views';
      const userRating = this.userNoteRatings.get(note.id?.toString());
      
      // Create rating display
      let ratingDisplay = '';
      if (note.rating_formatted && note.rating_formatted !== '') {
        ratingDisplay = `
          <span class="note-rating">
            <span class="overall-rating">★ ${note.rating_formatted}</span>
            <span class="user-rating clickable" data-type="note" data-id="${note.id}">
              ${userRating ? `Your: ${userRating.toFixed(1)}` : 'Rate'}
            </span>
          </span>
        `;
      } else {
        ratingDisplay = `
          <span class="note-rating">
            <span class="overall-rating">No rating</span>
            <span class="user-rating clickable" data-type="note" data-id="${note.id}">Rate</span>
          </span>
        `;
      }
      
      noteItem.innerHTML = `
        <div class="note-title">${this.escapeHtml(note.title || 'Untitled Note')}</div>
        <div class="note-snippet">${this.escapeHtml(note.snippet || 'No preview available')}</div>
        <div class="note-meta">
          <span class="note-views">${viewsText}</span>
          ${ratingDisplay}
        </div>
      `;
      
      noteItem.addEventListener('click', () => {
        this.selectNote(note, noteItem);
      });
      
      this.notesList.appendChild(noteItem);
    });
  }
  
  async selectNote(note, noteItem) {
    // Remove active class from all note items
    document.querySelectorAll('.note-item').forEach(item => {
      item.classList.remove('active');
    });
    
    // Add active class to selected note
    noteItem.classList.add('active');
    
    // Increment note view count only if not already viewed in this session
    if (note.id && !this.viewedNotes.has(note.id)) {
      try {
        await this.incrementNoteViews(note.id);
        // Mark this note as viewed
        this.viewedNotes.add(note.id);
        // Update the view count in the UI
        this.updateNoteViewCount(note.id, noteItem);
      } catch (error) {
        console.error('Error incrementing note view count:', error);
        // Don't show error to user, just log it
      }
    }
    
    // Show note content
    this.showNoteContent(note);
  }
  
  showNoteContent(note) {
    this.noteContent.innerHTML = `
      <div class="note-content-title">${this.escapeHtml(note.title || 'Untitled Note')}</div>
      <div class="note-content-body">${note.content || '<p>No content available</p>'}</div>
    `;
  }
  
  showLoading() {
    this.notesList.innerHTML = '<div class="loading">Loading notes...</div>';
    this.noteContent.innerHTML = '<div class="loading">Loading content...</div>';
  }
  
  showError(message) {
    this.notesList.innerHTML = `<div class="empty-state"><h3>Error</h3><p>${message}</p></div>`;
    this.noteContent.innerHTML = `<div class="empty-state"><h3>Error</h3><p>${message}</p></div>`;
  }
  
  showEmptyState() {
    this.notesList.innerHTML = '<div class="empty-state"><h3>No Notes</h3><p>This notebook doesn\'t have any notes yet.</p></div>';
    this.noteContent.innerHTML = '<div class="empty-state"><h3>No Content</h3><p>Select a note to view its content.</p></div>';
  }
  
  clearModalContent() {
    this.notesList.innerHTML = '';
    this.noteContent.innerHTML = '';
    this.currentNotebookId = null;
    this.currentNotes = [];
    this.currentNote = null;
  }
  
  escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  }
  
  async incrementNotebookViews(notebookId) {
    try {
      const response = await fetch(`/api/notebook/${notebookId}/view`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
      });
      
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      
      const data = await response.json();
      console.log('Notebook view count incremented:', data);
    } catch (error) {
      console.error('Error incrementing notebook view count:', error);
      // Don't throw error, just log it - view counting shouldn't break the modal
    }
  }
  
  async incrementNoteViews(noteId) {
    try {
      const response = await fetch(`/api/note/${noteId}/view`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
      });
      
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      
      const data = await response.json();
      console.log('Note view count incremented:', data);
    } catch (error) {
      console.error('Error incrementing note view count:', error);
      // Don't throw error, just log it - view counting shouldn't break the modal
    }
  }
  
  openRatingDialog(type, id, targetElement) {
    // Create rating dialog
    const dialog = document.createElement('div');
    dialog.className = 'rating-dialog-overlay';
    dialog.innerHTML = `
      <div class="rating-dialog">
        <div class="rating-dialog-header">
          <h3>Rate ${type === 'notebook' ? 'Notebook' : 'Note'}</h3>
          <button class="rating-dialog-close">&times;</button>
        </div>
        <div class="rating-dialog-body">
          <div class="rating-stars">
            <button class="star" data-rating="1">★</button>
            <button class="star" data-rating="2">★</button>
            <button class="star" data-rating="3">★</button>
            <button class="star" data-rating="4">★</button>
            <button class="star" data-rating="5">★</button>
          </div>
          <div class="rating-input">
            <label for="rating-value">Rating (0.0 - 5.0):</label>
            <input type="number" id="rating-value" min="0" max="5" step="0.1" value="0">
          </div>
          <div class="rating-buttons">
            <button class="rating-submit">Submit Rating</button>
            <button class="rating-clear">Clear Rating</button>
            <button class="rating-cancel">Cancel</button>
          </div>
        </div>
      </div>
    `;
    
    document.body.appendChild(dialog);
    
    // Get current rating if exists
    let currentRating = 0;
    if (type === 'notebook') {
      currentRating = this.userNotebookRating || 0;
    } else {
      currentRating = this.userNoteRatings.get(id) || 0;
    }
    
    const ratingInput = dialog.querySelector('#rating-value');
    ratingInput.value = currentRating;
    
    // Update stars based on current rating
    this.updateStars(dialog, currentRating);
    
    // Add event listeners
    dialog.querySelector('.rating-dialog-close').addEventListener('click', () => this.closeRatingDialog(dialog));
    dialog.querySelector('.rating-cancel').addEventListener('click', () => this.closeRatingDialog(dialog));
    dialog.querySelector('.rating-clear').addEventListener('click', () => this.clearRating(type, id, targetElement, dialog));
    dialog.querySelector('.rating-submit').addEventListener('click', () => this.submitRating(type, id, targetElement, dialog));
    
    // Star click handlers
    dialog.querySelectorAll('.star').forEach(star => {
      star.addEventListener('click', (e) => {
        const rating = parseFloat(e.target.getAttribute('data-rating'));
        ratingInput.value = rating;
        this.updateStars(dialog, rating);
      });
    });
    
    // Input change handler
    ratingInput.addEventListener('input', (e) => {
      const rating = parseFloat(e.target.value) || 0;
      this.updateStars(dialog, rating);
    });
    
    // Click outside to close
    dialog.addEventListener('click', (e) => {
      if (e.target === dialog) {
        this.closeRatingDialog(dialog);
      }
    });
  }
  
  updateStars(dialog, rating) {
    const stars = dialog.querySelectorAll('.star');
    stars.forEach((star, index) => {
      const starRating = index + 1;
      if (starRating <= rating) {
        star.classList.add('active');
      } else {
        star.classList.remove('active');
      }
    });
  }
  
  async submitRating(type, id, targetElement, dialog) {
    const rating = parseFloat(dialog.querySelector('#rating-value').value);
    
    if (rating < 0 || rating > 5) {
      alert('Rating must be between 0.0 and 5.0');
      return;
    }
    
    try {
      const endpoint = type === 'notebook' ? `/api/notebook/${id}/rate` : `/api/note/${id}/rate`;
      const response = await fetch(endpoint, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({ rating })
      });
      
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      
      const data = await response.json();
      console.log('Rating submitted:', data);
      
      // Update the UI
      this.updateRatingDisplay(type, id, targetElement, rating);
      
      // Update the overall rating in the UI
      this.updateOverallRating(type, id, data.average_rating);
      
      // Close dialog
      this.closeRatingDialog(dialog);
      
    } catch (error) {
      console.error('Error submitting rating:', error);
      alert('Failed to submit rating. Please try again.');
    }
  }
  
  async clearRating(type, id, targetElement, dialog) {
    try {
      const endpoint = type === 'notebook' ? `/api/notebook/${id}/rate` : `/api/note/${id}/rate`;
      const response = await fetch(endpoint, {
        method: 'DELETE',
        headers: {
          'Content-Type': 'application/json',
        }
      });
      
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      
      const data = await response.json();
      console.log('Rating cleared:', data);
      
      // Update the UI
      this.updateRatingDisplay(type, id, targetElement, null);
      
      // Update the overall rating in the UI
      this.updateOverallRating(type, id, data.average_rating);
      
      // Close dialog
      this.closeRatingDialog(dialog);
      
    } catch (error) {
      console.error('Error clearing rating:', error);
      alert('Failed to clear rating. Please try again.');
    }
  }
  
  updateRatingDisplay(type, id, targetElement, rating) {
    if (type === 'notebook') {
      this.userNotebookRating = rating;
      if (rating) {
        targetElement.textContent = `Your: ${rating.toFixed(1)}`;
      } else {
        targetElement.textContent = 'Rate this';
      }
    } else {
      if (rating) {
        this.userNoteRatings.set(id, rating);
        targetElement.textContent = `Your: ${rating.toFixed(1)}`;
      } else {
        this.userNoteRatings.delete(id);
        targetElement.textContent = 'Rate';
      }
    }
  }
  
  updateOverallRating(type, id, newAverageRating) {
    console.log('updateOverallRating called:', { type, id, newAverageRating });
    
    if (type === 'notebook') {
      // Update the notebook's overall rating in the modal header
      const ratingEl = document.getElementById('modal-rating');
      console.log('Found rating element:', ratingEl);
      
      if (ratingEl) {
        const overallRatingSpan = ratingEl.querySelector('.overall-rating');
        console.log('Found overall rating span:', overallRatingSpan);
        
        if (overallRatingSpan) {
          if (newAverageRating > 0) {
            overallRatingSpan.textContent = `★ ${newAverageRating.toFixed(1)}`;
            console.log('Updated overall rating to:', `★ ${newAverageRating.toFixed(1)}`);
          } else {
            overallRatingSpan.textContent = 'No rating';
            console.log('Updated overall rating to: No rating');
          }
        }
      }
      
      // Also update the featured page tile rating
      this.updateFeaturedTileRating(id, newAverageRating);
    } else {
      // Update the note's overall rating in the notes list
      const noteItems = document.querySelectorAll('.note-item');
      noteItems.forEach(item => {
        const noteId = item.getAttribute('data-note-id');
        if (noteId === id) {
          const ratingEl = item.querySelector('.note-rating .overall-rating');
          if (ratingEl) {
            if (newAverageRating > 0) {
              ratingEl.textContent = `★ ${newAverageRating.toFixed(1)}`;
            } else {
              ratingEl.textContent = 'No rating';
            }
          }
        }
      });
    }
  }
  
  async incrementInitialNoteView(note) {
    if (note.id && !this.viewedNotes.has(note.id)) {
      try {
        await this.incrementNoteViews(note.id);
        // Mark this note as viewed
        this.viewedNotes.add(note.id);
        // Update the view count in our local data
        note.views = (note.views || 0) + 1;
        console.log(`Incremented initial view count for note ${note.id} to ${note.views}`);
      } catch (error) {
        console.error('Error incrementing initial note view count:', error);
      }
    }
  }
  
  updateNoteViewCount(noteId, noteItem) {
    // Find the note in our current notes array to get the updated view count
    const note = this.currentNotes.find(n => n.id === noteId);
    if (note) {
      // Increment the view count in our local data
      note.views = (note.views || 0) + 1;
      
      // Update the view count display in the note item
      const viewsElement = noteItem.querySelector('.note-views');
      if (viewsElement) {
        viewsElement.textContent = `${note.views} views`;
      }
      
      console.log(`Updated view count for note ${noteId} to ${note.views}`);
    }
  }
  
  updateFeaturedTileViewCount(notebookId) {
    // Find the notebook tile on the featured page
    const notebookTile = document.querySelector(`[data-notebook-id="${notebookId}"]`)?.closest('.notebook-card');
    if (notebookTile) {
      // Find the views element in the tile
      const viewsElement = notebookTile.querySelector('.notebook-views');
      if (viewsElement) {
        // Get current view count and increment it
        const currentViews = parseInt(viewsElement.textContent) || 0;
        const newViews = currentViews + 1;
        viewsElement.textContent = `${newViews} views`;
        console.log(`Updated featured tile view count for notebook ${notebookId} to ${newViews}`);
      }
    }
  }
  
  updateFeaturedTileRating(notebookId, newAverageRating) {
    // Find the notebook tile on the featured page
    const notebookTile = document.querySelector(`[data-notebook-id="${notebookId}"]`)?.closest('.notebook-card');
    if (notebookTile) {
      // Find the rating element in the tile
      const ratingElement = notebookTile.querySelector('.notebook-rating');
      if (ratingElement) {
        if (newAverageRating > 0) {
          ratingElement.textContent = `★ ${newAverageRating.toFixed(1)}`;
        } else {
          ratingElement.textContent = '';
        }
        console.log(`Updated featured tile rating for notebook ${notebookId} to ${newAverageRating}`);
      }
    }
  }
  
  closeRatingDialog(dialog) {
    document.body.removeChild(dialog);
  }
}

// Initialize modal when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
  new NotebookModal();
});
