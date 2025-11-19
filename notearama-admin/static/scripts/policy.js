// Ensure that the DOM has been loaded.
window.onload = () => {
  console.log("ON LOAD");
  // Manage cookie policy.
  const cookiePolicy = document.getElementById('cookie-policy');
  let cookiePreference = localStorage.getItem('cookie-policy1.0');

  if (cookiePreference === null) {
    // Show cookie policy banner
    cookiePolicy.classList.add('visible');

    const cookieAccept = document.getElementById('cookie-accept');
    cookieAccept.addEventListener('click', () => {
      localStorage.setItem('cookie-policy1.0', 'accepted');
      cookiePolicy.classList.remove('visible');

      // Add scripts to install cookies.
    });
    const cookieDecline = document.getElementById('cookie-decline');
    cookieDecline.addEventListener('click', () => {
      localStorage.setItem('cookie-policy1.0', 'declined');
      cookiePolicy.classList.remove('visible');
    });
  } else {
    cookiePolicy.classList.remove('visible');
  }
};