window.addEventListener("load", () => {
  const searchNotebooksInput = document.getElementById("search-notebooks-input");
  const liveSearchResults = document.getElementById("search-notebooks-results");

  if (searchNotebooksInput) {
    console.log("EVENTS!!!")
    searchNotebooksInput.addEventListener("input", async (e) => {
      const query = e.target.value.trim();
      console.log("QUERY: ", query);

      sendNotebookQuery(query);
    });

    // searchNotebooksInput.addEventListener("keydown", async (e) => {
    //   e.preventDefault(); // Disable submit. We just want live updates.
    // });
  }

  document.addEventListener("click", (e) => {
    if (!liveSearchResults.contains(e.target)) {
      // Click occurred outside the search container
      liveSearchResults.classList.add("hidden");
    }
  });

  const sendNotebookQuery = async (query) => {
    const encoded = encodeURIComponent(query);
    const res = await fetch(`/notebooks/search?title=${encoded}`, {
      method: "GET",
      headers: { "Accept-Encoding": "gzip, br", "X-Notearama-Fetch": "true" },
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

  const renderSearchDropDown = (notebooks) => {
    liveSearchResults.innerHTML = "";

    if (notebooks.length === 0) {
      liveSearchResults.classList.add("hidden");
      return
    }

    liveSearchResults.classList.remove("hidden");

    const headerLi = document.createElement('li');
    headerLi.classList.add('search-users-results');
    headerLi.classList.add("search-users-border-bottom");
    headerLi.classList.add("pointer-none");
    headerLi.classList.add("bold");

    const headerA = document.createElement('a');
    headerA.href = "#";
    headerA.classList.add('search-users-results');

    // <img src="/icon-link" class="search" />
    const headerImg = document.createElement('img');
    headerImg.src = "/static/icons/outbound.svg"; // fallback if needed
    headerImg.classList.add('search-users-results');
    headerImg.classList.add("hidden");


    // TITLE
    const headerTitleDiv = document.createElement('div');
    headerTitleDiv.classList.add('search-notebooks-results');
    headerTitleDiv.textContent = "Title:";

    // CATEGORY
    const headerCategoryDiv = document.createElement('div');
    headerCategoryDiv.classList.add('search-notebooks-results');
    headerCategoryDiv.textContent = "Category:";

    // FEATURED
    const headerFeaturedDiv = document.createElement('div');
    headerFeaturedDiv.classList.add('search-notebooks-results');
    headerFeaturedDiv.textContent = "Featured:";

    // Assemble the tree
    headerA.appendChild(headerImg);
    headerA.appendChild(headerTitleDiv);
    headerA.appendChild(headerCategoryDiv);
    headerA.appendChild(headerFeaturedDiv);
    headerLi.appendChild(headerA);

    liveSearchResults.appendChild(headerLi);


    notebooks.forEach((notebook, idx, arr) => {
      const li = document.createElement('li');
      li.classList.add('search-users-results');
      if (idx !== arr.length) {
        li.classList.add("search-users-border-bottom");
      }

      // <a href="/profile/user-id" class="search">
      const a = document.createElement('a');
      a.href = `/edit-content/${notebook.userUsername}/notebook/${notebook.notebookId}/note/${notebook.firstNoteId}`;
      a.classList.add('search-users-results');

      // <img src="/icon-link" class="search" />
      const img = document.createElement('img');
      img.src = "/static/icons/outbound.svg"; // fallback if needed
      img.classList.add('search-users-results');


      // TITLE
      const titleDiv = document.createElement('div');
      titleDiv.classList.add('search-notebooks-results');
      titleDiv.textContent = notebook.notebookTitle;

      // CATEGORY
      const categoryDiv = document.createElement('div');
      categoryDiv.classList.add('search-notebooks-results');
      categoryDiv.textContent = categoriesMapById[notebook.notebookCategory];

      // FEATURED
      const featuredDiv = document.createElement('div');
      featuredDiv.classList.add('search-notebooks-results');
      featuredDiv.textContent = notebook.notebookFeatured;

      // Assemble the tree
      a.appendChild(img);
      a.appendChild(titleDiv);
      a.appendChild(categoryDiv);
      a.appendChild(featuredDiv);
      li.appendChild(a);

      liveSearchResults.appendChild(li);
    });
  }

});


const categoriesMapById = {
  1: "Animals",
  2: "Architecture",
  3: "Art & Design",
  4: "Automotive",
  5: "Business",
  6: "Education",
  7: "Entertainment",
  8: "Fashion",
  9: "Finance",
  10: "Fitness",
  11: "Food & Drink",
  12: "History",
  13: "Health & Beauty",
  14: "Home & Garden",
  15: "How-To/DIY",
  16: "Lifestyle",
  17: "Literature",
  18: "Music",
  19: "Nature",
  20: "Politics",
  21: "Religion & Spirituality",
  22: "Science",
  23: "Sports",
  24: "Technology",
  25: "Travel"
};