const signOutFunc = async () => {
  const res = await fetch("/signout", {
    method: "POST",
  });

  if (res.ok) {
    const body = await res.json();

    if (body.location) {
      window.location = body.location;
    }
  } else {
    const err = res.json();
  }
}


// Ensure that the DOM has been loaded.

window.addEventListener('load', () => {
  const signOut = document.getElementById("sign-out");

  if (signOut !== null) {
    signOut.addEventListener("click", signOutFunc);
  }

  const search = document.getElementById("search-bar");
  // search.placeholder = "Search Notearama";
  const searchButton = document.getElementById("search-butt");
  const searchForm = document.getElementById("search-form");

  searchButton.addEventListener('mouseenter', () => {
    searchButton.classList.add('search-butt-hover');
    // searchIcon.classList.add('search-icon-hover');
  });

  searchButton.addEventListener('mouseleave', () => {
    searchButton.classList.remove('search-butt-hover');
  });

  // Add event listener for when the input gains focus
  search.addEventListener('focus', () => {
    searchButton.classList.add('search-butt-focus');
  });

  // Add event listener for when the search loses focus
  search.addEventListener('blur', () => {
    searchButton.classList.remove('search-butt-focus');
  });

  // Set event handlers for sign up and login

  // Manage cookie policy.
  const cookiePolicy = document.getElementById('cookie-policy');
  let cookiePreference = localStorage.getItem('cookie-policy1.0');

  if (cookiePolicy) {
    if (cookiePreference === null) {
      // Show cookie policy banner
      cookiePolicy.classList.add('visible');

      const cookieAccept = document.getElementById('cookie-accept');
      cookieAccept.addEventListener('click', () => {
        localStorage.setItem('cookie-policy1.0', 'accepted');
        cookiePolicy.classList.add('none');

        // Add scripts to install cookies.
      });
    } else {
      cookiePolicy.classList.add('none');
    }
  }
});