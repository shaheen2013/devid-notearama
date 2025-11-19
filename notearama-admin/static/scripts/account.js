
window.addEventListener("load", () => {
  const adminLink = document.getElementById("admins");
  const usersLink = document.getElementById("users");
  const submissionsLink = document.getElementById("submissions");
  const notebooksLink = document.getElementById("notebooks");

  const adminsIcon = document.getElementById("icon-admins");
  const usersIcon = document.getElementById("icon-users");
  const submissionsIcon = document.getElementById("icon-submissions");
  const notebooksIcon = document.getElementById("icon-notebooks");


  if (adminLink) {
    adminLink.addEventListener("mouseenter", () => {
      adminLink.classList.add("hover");
      adminsIcon.classList.add("hover");
    });
    adminLink.addEventListener("mouseleave", () => {
      adminsIcon.classList.remove("hover");
      adminLink.classList.remove("hover");
    });
  }
  if (usersLink) {
    usersLink.addEventListener("mouseenter", () => {
      usersLink.classList.add("hover");
      usersIcon.classList.add("hover");
    });
    usersLink.addEventListener("mouseleave", () => {
      usersIcon.classList.remove("hover");
      usersLink.classList.remove("hover");
    });
  }
  if (submissionsLink) {
    submissionsLink.addEventListener("mouseenter", () => {
      submissionsLink.classList.add("hover");
      submissionsIcon.classList.add("hover");
    });
    submissionsLink.addEventListener("mouseleave", () => {
      submissionsIcon.classList.remove("hover");
      submissionsLink.classList.remove("hover");
    });
  }
  if (notebooksLink) {
    notebooksLink.addEventListener("mouseenter", () => {
      notebooksLink.classList.add("hover");
      notebooksIcon.classList.add("hover");
    });
    notebooksLink.addEventListener("mouseleave", () => {
      notebooksIcon.classList.remove("hover");
      notebooksLink.classList.remove("hover");
    });
  }
});
