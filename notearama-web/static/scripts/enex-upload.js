document.addEventListener('DOMContentLoaded', function() {
    const uploadButton = document.getElementById('upload-enex');
    const modal = document.getElementById('enex-upload-modal');
    const closeModal = document.getElementById('close-enex-modal');
    const cancelButton = document.getElementById('cancel-enex-upload');
    const form = document.getElementById('enex-upload-form');
    const fileInput = document.getElementById('enex-file');
    const fileLabel = document.querySelector('.enex-file-label');
    const fileText = document.querySelector('.enex-file-text');
    const progressDiv = document.querySelector('.enex-upload-progress');
    const progressFill = document.querySelector('.enex-progress-fill');
    const progressText = document.querySelector('.enex-progress-text');
    const submitButton = document.getElementById('submit-enex-upload');
    const importsSection = document.getElementById('enex-imports-section');
    const importsList = document.getElementById('enex-imports-list');

    // Track active polling interval
    let activePollingInterval = null;

    // Check if elements exist
    if (!uploadButton) {
        console.error('Upload button not found');
        return;
    }

    // Open modal
    uploadButton.addEventListener('click', function(e) {
        e.preventDefault();
        e.stopPropagation();
        
        // Hide any OAuth modal that might be showing
        const oauthModal = document.getElementById('oauth-options');
        if (oauthModal) {
            oauthModal.classList.add('none');
        }
        
        modal.classList.add('show');
        loadImportsList();
    });

    // Close modal
    function closeModalFunction() {
        // Stop any active polling
        if (activePollingInterval) {
            clearInterval(activePollingInterval);
            activePollingInterval = null;
            console.log('Stopped ENEX progress polling due to modal close');
        }
        
        modal.classList.remove('show');
        resetForm();
    }

    closeModal.addEventListener('click', closeModalFunction);
    cancelButton.addEventListener('click', closeModalFunction);

    // Close modal when clicking outside
    modal.addEventListener('click', function(e) {
        if (e.target === modal) {
            closeModalFunction();
        }
    });

    // File input change
    fileInput.addEventListener('change', function() {
        const file = this.files[0];
        if (file) {
            // Validate file extension
            if (!file.name.toLowerCase().endsWith('.enex')) {
                alert('Please select a .enex file');
                this.value = '';
                return;
            }

            // Validate file size (500MB)
            if (file.size > 500 * 1024 * 1024) {
                alert('File too large. Maximum size is 500MB');
                this.value = '';
                return;
            }

            fileText.textContent = file.name;
            fileLabel.classList.add('has-file');
        } else {
            fileText.textContent = 'Choose .enex file';
            fileLabel.classList.remove('has-file');
        }
    });

    // Form submission
    form.addEventListener('submit', async function(e) {
        e.preventDefault();
        
        const file = fileInput.files[0];
        if (!file) {
            alert('Please select a file to upload');
            return;
        }

        const formData = new FormData();
        formData.append('enex_file', file);

        // Show progress
        progressDiv.classList.add('show');
        progressFill.style.width = '0%';
        progressText.textContent = 'Uploading file...';
        submitButton.disabled = true;
        submitButton.textContent = 'Uploading...';

        try {
            // Simulate progress
            let progress = 0;
            const progressInterval = setInterval(() => {
                progress += Math.random() * 15;
                if (progress > 90) progress = 90;
                progressFill.style.width = progress + '%';
            }, 200);

            const response = await fetch('/enex/upload', {
                method: 'POST',
                body: formData,
                credentials: 'include'
            });

            clearInterval(progressInterval);
            progressFill.style.width = '100%';

            const result = await response.json();
            
            if (response.ok) {
                progressText.textContent = 'File uploaded successfully! Processing...';
                
                // Start polling for progress updates
                const importId = result.import_id;
                if (importId) {
                    activePollingInterval = pollProcessingProgress(importId);
                } else {
                    // Fallback to old behavior
                    setTimeout(() => {
                        alert('File uploaded successfully! Your notebook will be processed and available for submission shortly.');
                        closeModalFunction();
                        loadImportsList();
                    }, 1000);
                }
            } else {
                throw new Error(result.error || 'Upload failed');
            }
        } catch (error) {
            console.error('Upload error:', error);
            alert('Upload failed: ' + error.message);
            progressDiv.classList.remove('show');
        } finally {
            submitButton.disabled = false;
            submitButton.textContent = 'Upload';
        }
    });

    // Reset form
    function resetForm() {
        form.reset();
        fileText.textContent = 'Choose .enex file';
        fileLabel.classList.remove('has-file');
        progressDiv.classList.remove('show');
        progressFill.style.width = '0%';
        progressFill.style.background = ''; // Reset background color
        submitButton.disabled = false;
        submitButton.textContent = 'Upload';
        submitButton.onclick = null; // Remove any custom onclick handler
    }

    // Load imports list
    async function loadImportsList() {
        try {
            const response = await fetch('/enex/imports', {
                credentials: 'include'
            });
            
            if (response.ok) {
                const imports = await response.json();
                
                if (imports.length > 0) {
                    importsSection.classList.add('show');
                    importsList.innerHTML = imports.map(imp => {
                        const status = JSON.parse(imp.status);
                        const statusClass = typeof status === 'string' ? status.toLowerCase() : status.status || 'uploaded';
                        const statusText = typeof status === 'string' ? status : (status.status || 'uploaded');
                        
                        return `
                            <div class="enex-import-item">
                                <div class="enex-import-filename">${imp.filename}</div>
                                <div class="enex-import-status ${statusClass}">${statusText}</div>
                                <div class="enex-import-date">${new Date(imp.created_at).toLocaleDateString()}</div>
                            </div>
                        `;
                    }).join('');
                } else {
                    importsSection.classList.remove('show');
                }
            }
        } catch (error) {
            console.error('Failed to load imports:', error);
        }
    }

    // Poll processing progress
    function pollProcessingProgress(importId) {
        const maxAttempts = 120; // 10 minutes with 5-second intervals
        let attempts = 0;
        
        const pollInterval = setInterval(async () => {
            attempts++;
            
            try {
                const response = await fetch(`/enex/progress/${importId}`, {
                    credentials: 'include'
                });
                
                if (response.ok) {
                    const progress = await response.json();
                    
                    // Update progress display
                    const progressText = document.querySelector('.enex-progress-text');
                    const progressFill = document.querySelector('.enex-progress-fill');
                    
                    if (progress.status === 'Completed') {
                        progressText.textContent = 'Processing completed successfully!';
                        progressFill.style.width = '100%';
                        
                        // Update button to show "Close"
                        const submitButton = document.getElementById('submit-enex-upload');
                        submitButton.disabled = false;
                        submitButton.textContent = 'Close';
                        submitButton.onclick = function(e) {
                            e.preventDefault();
                            closeModalFunction();
                            loadImportsList();
                        };
                        
                        clearInterval(pollInterval);
                    } else if (progress.status === 'Failed') {
                        progressText.textContent = `Processing failed: ${progress.error_message || 'Unknown error'}`;
                        progressFill.style.width = '100%';
                        progressFill.style.background = '#ff4444';
                        
                        // Update button to show "Close"
                        const submitButton = document.getElementById('submit-enex-upload');
                        submitButton.disabled = false;
                        submitButton.textContent = 'Close';
                        submitButton.onclick = function(e) {
                            e.preventDefault();
                            closeModalFunction();
                        };
                        
                        clearInterval(pollInterval);
                    } else {
                        // Update progress
                        const notebooksProcessed = progress.notebooks_processed || 0;
                        const notesProcessed = progress.notes_processed || 0;
                        const currentNotebook = progress.current_notebook || 'Processing...';
                        
                        progressText.textContent = `Processing notebook: ${currentNotebook} (${notebooksProcessed} notebooks, ${notesProcessed} notes processed)`;
                        
                        // Estimate progress (rough calculation)
                        const estimatedProgress = Math.min(90, (notebooksProcessed + notesProcessed) * 2);
                        progressFill.style.width = estimatedProgress + '%';
                    }
                } else if (response.status === 404) {
                    // Import not found, stop polling
                    clearInterval(pollInterval);
                }
            } catch (error) {
                console.error('Progress polling error:', error);
            }
            
            // Stop polling after max attempts
            if (attempts >= maxAttempts) {
                clearInterval(pollInterval);
                const progressText = document.querySelector('.enex-progress-text');
                progressText.textContent = 'Processing is taking longer than expected. Please check back later.';
                
                // Update button to show "Close"
                const submitButton = document.getElementById('submit-enex-upload');
                submitButton.disabled = false;
                submitButton.textContent = 'Close';
                submitButton.onclick = function(e) {
                    e.preventDefault();
                    closeModalFunction();
                };
            }
        }, 5000); // Poll every 5 seconds
        
        return pollInterval;
    }

    // Load imports on page load
    loadImportsList();
});
