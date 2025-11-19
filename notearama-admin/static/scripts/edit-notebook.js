window.addEventListener("load", () => {
  const currentCategory = document.getElementById("current-category");
  let currentCategoryId = categoriesMapByName[currentCategory.innerText];
  
  const categoryUpdateButton = document.getElementById("category");
  const modalUpdateCategory = document.getElementById("modal-update-category");
  const categoryCancel = document.getElementById("category-cancel");
  const categorySubmit = document.getElementById("category-update");
  const errCategory = document.getElementById("err-category");
  const selectCategory = document.getElementById("category-select");

  if (categoryUpdateButton) {
    categoryUpdateButton.addEventListener("click", (e) => {
      e.preventDefault();

      if (modalUpdateCategory) {
        modalUpdateCategory.classList.remove("none");
      }
    });
  }

  if (categoryCancel) {
    categoryCancel.addEventListener("click", (e) => {
      e.preventDefault();

      if (modalUpdateCategory) {
        modalUpdateCategory.classList.add("none");
      }
    });
  }

  if (categorySubmit) {
    categorySubmit.addEventListener("click", (e) => {
      e.preventDefault();

        errCategory.innerText = "";

      let id = parseInt(selectCategory.value, 10);
      if (Number.isNaN(id)) {
        id = 1; // Animals
      }

      if (id == currentCategoryId) {
        errCategory.innerText = "please select a new category.";
        return
      }

      const body = {
        id, // Notebook category
      };

      updateCategory(body);
    });
  }



  const featureButton = document.getElementById("feature");

  if (featureButton) {
    featureButton.addEventListener("click", async (e) => {
      e.preventDefault();

      flipFeatured();
    });
  }

  const deleteButton = document.getElementById("delete");
  const deleteConfirmationModal = document.getElementById("modal-delete-notebook");
  const deleteConfirmButton = document.getElementById("submit-deletion");
  const deleteCancelButton = document.getElementById("cancel-deletion");

  if (deleteButton) {
    deleteButton.addEventListener("click", (e) => {
      e.preventDefault();

      if (deleteConfirmationModal) {
        deleteConfirmationModal.classList.remove("none");
      }
    });
  }

  if (deleteConfirmButton) {
    deleteConfirmButton.addEventListener("click", (e) => {
      e.preventDefault();

      deleteNotebook();
    });
  }

  if (deleteCancelButton) {
    deleteCancelButton.addEventListener("click", (e) => {
      e.preventDefault();

      if (deleteConfirmationModal) {
        deleteConfirmationModal.classList.add("none");
      }
    });
  }




  const flipFeatured = async () => {
    const csrfToken = getCookie("seasurfarama");
    const segments = window.location.pathname.split('/');
    const res = await fetch(`/edit-featured/${segments[4]}`, {
      method: "PATCH",
      headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
    });

    if (res.ok) {
      featureButton.innerText = featureButton.innerText == "Feature" ? "Unfeature" : "Feature";
    } else {
      window.location = "/errors/500";
    }
  }

  const deleteNotebook = async () => {
    const csrfToken = getCookie("seasurfarama");
    const segments = window.location.pathname.split('/'); // segment[4] is the UUID for notebook
    const res = await fetch(`/notebook/delete/${segments[4]}`, {
      method: "DELETE",
      headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
    });

    if (res.ok) {
      const body = await res.json();
      window.location = body.location;
    } else {
      window.location = "/errors/500";
    }
  }

  const updateCategory = async (body) => {
    const to_send = JSON.stringify(body);
    const csrfToken = getCookie("seasurfarama");
    const segments = window.location.pathname.split('/'); // segment[4] is the UUID for notebook
    const res = await fetch(`/notebook/category/${segments[4]}`, {
      method: "PATCH",
      headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
      body: to_send,
    });

    if (res.ok) {
      currentCategoryId = body.id;
      newCategory = categoriesMapById[currentCategoryId];
      currentCategory.innerText = newCategory;
      modalUpdateCategory.classList.add("none");
    } else {
      errCategory.innerText = "error: could not update category.";
    } 
  }

});


function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

const categoriesMapByName = {
  "Animals": 1,
  "Architecture": 2,
  "Art & Design": 3,
  "Automotive": 4,
  "Business": 5,
  "Education": 6,
  "Entertainment": 7,
  "Fashion": 8,
  "Finance": 9,
  "Fitness": 10,
  "Food & Drink": 11,
  "History": 12,
  "Health & Beauty": 13,
  "Home & Garden": 14,
  "How-To/DIY": 15,
  "Lifestyle": 16,
  "Literature": 17,
  "Music": 18,
  "Nature": 19,
  "Politics": 20,
  "Religion & Spirituality": 21,
  "Science": 22,
  "Sports": 23,
  "Technology": 24,
  "Travel": 25
};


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
