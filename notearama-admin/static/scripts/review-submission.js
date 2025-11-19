function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}



window.addEventListener("load", () => {

  // Reject Submission
  const buttonReject = document.getElementById("reject");
  const modalReject = document.getElementById("modal-reject-submission");
  if (buttonReject) {
    buttonReject.addEventListener("click", (e) => {
      e.preventDefault();

      if (modalReject) {
        modalReject.classList.remove("none");
      }
    });
  }
  const rejectConfirm = document.getElementById("submit-rejection");
  if (rejectConfirm) {
    rejectConfirm.addEventListener("click", (e) => {
      e.preventDefault();

      submitRejection();
    });
  }
  const rejectCancel = document.getElementById("cancel-rejection");
  if (rejectCancel) {
    rejectCancel.addEventListener("click", (e) => {
      e.preventDefault();

      if (modalReject) {
        modalReject.classList.add("none");
      }
    })
  }
  const errRejection = document.getElementById("err-rejection");
  const submissionTitle = document.getElementById("submission-title");

  // Approve Submission.
  const buttonApprove = document.getElementById("approve");
  const modalApprove = document.getElementById("modal-approve-submission");
  if (buttonApprove) {
    buttonApprove.addEventListener("click", (e) => {
      e.preventDefault();

      if (modalApprove) {
        modalApprove.classList.remove("none");
      }
    });
  }
  const approvalConfirm = document.getElementById("submit-approve");
  if (approvalConfirm) {
    approvalConfirm.addEventListener("click", (e) => {
      e.preventDefault();


      let id = parseInt(selectApprove.value, 10);
      if (Number.isNaN(id)) {
        id = 1; // Animals
      }

      const featured = checkboxFeatured.checked;
      const body = JSON.stringify({
        id, // Notebook category
        featured,
      });
      
      submitApproval(body);
    });
  }
  const approveCancel = document.getElementById("cancel-approve");
  if (approveCancel) {
    approveCancel.addEventListener("click", (e) => {
      e.preventDefault();

      if (modalApprove) {
        modalApprove.classList.add("none");
      }
    })
  }
  const selectApprove = document.getElementById("approve-select");
  const errApprove = document.getElementById("err-approve");
  const checkboxFeatured = document.getElementById("checkbox-featured");

  // Close modals
  document.addEventListener("click", (e) => {

  });



  // FUNCTIONS
  const submitRejection = async () => {
      const segments = window.location.pathname.split('/');
      const id = segments[3];
      const body = JSON.stringify({ title: submissionTitle.innerText });
      console.log("TITLE JSON: ", body);


      const csrfToken = getCookie("seasurfarama");

      const res = await fetch(`/submissions/reject/${id}`, {
        method: "DELETE",
        headers: { "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
        body,
      });

      if (res.ok) {
        window.location = "/manage-submissions";
      } else {
        errRejection.innerText = "An error occured while trying to delete this submission.";
      }
  }

  const submitApproval = async (body) => {
    const segments = window.location.pathname.split('/');
    const id = segments[3];
    const csrfToken = getCookie("seasurfarama");

    const res = await fetch(`/submissions/approve/${id}`, {
      method: "POST",
      headers: { "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
      body,
    });

    if (res.ok) {
      window.location = "/manage-submissions";
    } else {
      errApprove.innerText = "An error occured while trying to approve this submission.";
    }
  }

});

window.addEventListener("beforeunload", () => {
  const segments = window.location.pathname.split('/');
  const uuid = segments[3];
  navigator.sendBeacon(`/submissions/review/unload/${uuid}`);
});