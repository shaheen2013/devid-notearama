window.addEventListener("load", () => {
  const createUserButton = document.getElementById("create-user");

  if (createUserButton) {
    createUserButton.addEventListener("click", () => {
      window.location = "/users/create";
    });
  }

  const searchUsersInput = document.getElementById("search-users-email");
  const liveSearchResults = document.getElementById("search-users-results");
  const pageSearchContainer = document.getElementById("search-users-page-cont");
  const pageSearchResults = document.getElementById("search-users-page");

  if (searchUsersInput) {
    searchUsersInput.addEventListener("input", async (e) => {
      const query = e.target.value.trim();
      pageSearchContainer.classList.add("hidden");

      sendUserQuery(query);
    });

    searchUsersInput.addEventListener("keydown", async (e) => {
      const query = e.target.value.trim();

      if (e.key === 'Enter') {
        console.log("ENTER PRESSED");
        e.preventDefault(); // prevent form submit
        
        submitUserQuery(query);
      }
    });
  }

  document.addEventListener("click", (e) => {
    if (!liveSearchResults.contains(e.target)) {
      // Click occurred outside the search container
      liveSearchResults.classList.add("hidden");
    }
  });

  const sendUserQuery = async (query) => {
    const encoded = encodeURIComponent(query);
    const res = await fetch(`/users/search?email=${encoded}`, {
      method: "GET",
      headers: { "X-Notearama-Fetch": "true" },
    });

    if (res.ok) {
      const body = await res.json();
      // Populate the drop-down list.
      console.log("QUERY RES: ", body);
      renderSearchDropDown(body);
    } else if (res.status >= 400 && res.status <= 500) {
      const body = await res.json();
      if (body.location) {
        window.location = body.location;
      }
    } else {
      window.location = "/errors/500";
    }
  }

  const submitUserQuery = async (query) => {
    const encoded = encodeURIComponent(query);
    const res = await fetch(`/users/search?email=${encoded}`, {
      method: "GET",
      headers: { "X-Notearama-Fetch": "true" },
    });

    if (res.ok) {
      const body = await res.json();
      // Populate the page list.
      console.log("QUERY RES: ", body);
      renderSearchPage(body);
    } else if (res.status >= 400 && res.status <= 500) {
      const body = await res.json();
      if (body.location) {
        window.location = body.location;
      }
    } else {
      window.location = "/errors/500";
    }
  }

  const renderSearchDropDown = (users) => {
    liveSearchResults.innerHTML = "";

    if (users.length === 0) {
      liveSearchResults.classList.add("hidden");
      return
    }

    liveSearchResults.classList.remove("hidden");

    users.forEach((user, idx, arr) => {
      const li = document.createElement('li');
      li.classList.add('search-users-results');
      if (idx !== arr.length) {
        li.classList.add("search-users-border-bottom");
      }
      // li.classList.add("search-users-border-bottom");

      // <a href="/profile/user-id" class="search">
      const a = document.createElement('a');
      a.href = `/users/profile/${user.id}`;
      a.classList.add('search-users-results');

      // <img src="/icon-link" class="search" />
      const img = document.createElement('img');
      img.src = "/static/icons/outbound.svg"; // fallback if needed
      img.classList.add('search-users-results');

      // <div class="search-email">user email</div>
      const emailDiv = document.createElement('div');
      emailDiv.classList.add('search-users-results');
      emailDiv.textContent = user.email;

      // <div class="search-name">user name</div>
      const nameDiv = document.createElement('div');
      nameDiv.classList.add('search-users-results');
      nameDiv.textContent = user.name;

      // Assemble the tree
      a.appendChild(img);
      a.appendChild(emailDiv);
      a.appendChild(nameDiv);
      li.appendChild(a);

      liveSearchResults.appendChild(li);
    });
  }

  const renderSearchPage = (users) => {
    searchUsersInput.value = "";
    liveSearchResults.innerHTML = "";
    liveSearchResults.classList.add("hidden");

    pageSearchResults.innerHTML = "";

    if (users.length > 0) {
      pageSearchContainer.classList.remove("hidden");
    }

    users.forEach((user, idx, arr) => {
      const li = document.createElement('li');
      li.classList.add('search-users-page');
      if (idx !== arr.length) {
        li.classList.add("search-users-border-bottom");
      }
      // li.classList.add("search-users-border-bottom");

      // <a href="/profile/user-id" class="search">
      const a = document.createElement('a');
      a.href = `/users/profile/${user.id}`;
      a.classList.add('search-users-page');

      // <img src="/icon-link" class="search" />
      const uuidDiv = document.createElement('div');
      uuidDiv.classList.add('search-users-page');
      uuidDiv.classList.add('list-border-right');
      uuidDiv.textContent = user.id;

      // <div class="search-email">user email</div>
      const emailDiv = document.createElement('div');
      emailDiv.classList.add('search-users-page');
      emailDiv.classList.add('list-border-right');
      emailDiv.textContent = user.email;

      // <div class="search-name">user name</div>
      const nameDiv = document.createElement('div');
      nameDiv.classList.add('search-users-page');
      nameDiv.textContent = user.name;

      // Assemble the tree
      a.appendChild(uuidDiv);
      a.appendChild(emailDiv);
      a.appendChild(nameDiv);
      li.appendChild(a);

      pageSearchResults.appendChild(li);
    });
  }
});