
window.addEventListener("load", () => {
  const profileLink = document.getElementById("profile");
  const submissionsLink = document.getElementById("submissions");
  const notebooksLink = document.getElementById("notebooks");
  const collectionsLink = document.getElementById("collections");

  const profileIcon = document.getElementById("icon-profile");
  const submissionIcon = document.getElementById("icon-submission");
  const notebookIcon = document.getElementById("icon-notebook");
  const collectionIcon = document.getElementById("icon-collection");


  if (profileLink) {
    profileLink.addEventListener("mouseenter", () => {
      profileLink.classList.add("hover");
      profileIcon.classList.add("hover");
    });
    profileLink.addEventListener("mouseleave", () => {
      profileIcon.classList.remove("hover");
      profileLink.classList.remove("hover");
    });
  }
  if (submissionsLink) {
    submissionsLink.addEventListener("mouseenter", () => {
      submissionsLink.classList.add("hover");
      submissionIcon.classList.add("hover");
    });
    submissionsLink.addEventListener("mouseleave", () => {
      submissionIcon.classList.remove("hover");
      submissionsLink.classList.remove("hover");
    });
  }
  if (notebooksLink) {
    notebooksLink.addEventListener("mouseenter", () => {
      notebooksLink.classList.add("hover");
      notebookIcon.classList.add("hover");
    });
    notebooksLink.addEventListener("mouseleave", () => {
      notebookIcon.classList.remove("hover");
      notebooksLink.classList.remove("hover");
    });
  }
  if (collectionsLink) {
    collectionsLink.addEventListener("mouseenter", () => {
      collectionsLink.classList.add("hover");
      collectionIcon.classList.add("hover");
    });
    collectionsLink.addEventListener("mouseleave", () => {
      collectionIcon.classList.remove("hover");
      collectionsLink.classList.remove("hover");
    });
  }
});