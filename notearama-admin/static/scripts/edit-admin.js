import { getCookie, validateEmail, evalEmailSubmit } from "./forms.js";

export function stripNonNumeric(input) {
  if (!input) {
    return "";
  }
  // Replace all non-numeric characters with an empty string
  return input.replace(/\D/g, '');
}

export function validatePhone(input) {
    if (!input) {
      return false;
    }

    // Check if length is greater than 15
    if (input.length > 15) {
        return false;
    }

    // Check if the string contains only numeric characters using regex
    const regex = /^[0-9]+$/;
    return regex.test(input);
}

export function validateAlphabeticNoSpace(input, len) {
    // Check if length is greater than 64
    if (!input) {
      return true;
    }
    if (input.length > len) {
        return false;
    }

    // Check if the string contains only alphabetic characters using regex
    const regex = /^[A-Za-z]+$/;
    return regex.test(input);
}

export function validateAlphabeticWSpace(input, len) {
    // Check if length is greater than 64
    if (!input) {
      return true;
    }
    if (input.length > len) {
        return false;
    }

    // Check if the string contains only alphabetic characters using regex
    const regex = /^[A-Za-z\s]+$/;
    return regex.test(input);
}

function formatUSPhone(number) {
  if (number) {
    if (number.length === 10) {
      const output = ['('];

      for (let i=0; i < number.length; i++) {
        if (i === 2) {
          output.push(...[number[i], ')', ' ']);
        } else if (i === 5) {
          output.push(...[number[i], '-']);
        } else {
          output.push(number[i]);
        }
      }
      return output.join('');
    }
    return number;
  }
  return number;
}

export const getStates = async () => {
  const res = await fetch("/static/json/countries-states-obj.min.json", {
    method: "GET",
    headers: { "Accept-Encoding": "gzip, br", "X-Notearama-Fetch": "true" },
  });

  if (res.ok) {
    const jsonObj = await res.json();
    return jsonObj;
  }
}





window.addEventListener("load", async () => {
  // For admin deletion.
  const deleteConfirmationModal = document.getElementById("confirmation-modal");
  const deletAdminOpenModal = document.getElementById("open-admin-delete");
  const submitAdminDeletion = document.getElementById("submit-deletion");
  const cancelAdminDeletion = document.getElementById("cancel-deletion");

  const errAdminDelete = document.getElementById("err-admin-delete");

  if (deletAdminOpenModal) {
    deletAdminOpenModal.addEventListener("click", (e) => {
      e.preventDefault();

      deleteConfirmationModal.classList.remove("none");
    });
  }


  if (cancelAdminDeletion) {
    cancelAdminDeletion.addEventListener("click", (e) => {
      e.preventDefault();

      deleteConfirmationModal.classList.add("none");
    });
  }

  if (submitAdminDeletion) {
    submitAdminDeletion.addEventListener("click", async (e) => {
      e.preventDefault();

      const segments = window.location.pathname.split('/');
      // segments = ["", "admins", "profile", "1"]
      const id = segments[3];

      const res = await submitDeleteAdmin(id);
    });
  }

const submitDeleteAdmin = async (id) => {
  const csrfToken = getCookie("seasurfarama");
  const res = await fetch(`/admins/delete/${id}`, {
    method: "POST",
    headers: { "SEASURF": csrfToken, "X-Notearama-Fetch": "true" }
  });

  if (res.ok) {
    const body = await res.json();
    window.location = body.location;
  } else {
    const contentType = res.headers.get('Content-Type');
    if (contentType && contentType.includes('application/json')) {
      // If it's JSON, parse it
      let body = await res.json();
      errAdminDelete.textContent = body.error;
    } else if (contentType && contentType.includes('text/')) {
      window.location = "/errors/500";
    }
  }
}


// EDITING

  const statesByCountry = await getStates();

  const countries = document.getElementById("country");
  const states = document.getElementById("state");

  if (countries) {
    countries.addEventListener("change", () => {
      countries.blur();

      states.innerHTML = "";
      statesByCountry[countries.value]["states"].forEach((state, idx) => {
        const newOption = document.createElement('option');

        if (idx === 0) {
          newOption.classList.add("c-666");
        }
        newOption.classList.add("profile");
        newOption.value = state;
        newOption.textContent = state;

        states.appendChild(newOption);
      });

      states.removeAttribute("disabled");
    });

    countries.addEventListener("focusout", () => {
      countries.blur();
    });
  }

  if (states) {
    states.addEventListener("change", () => {
      states.blur();
    });
  }



  // Listen for clicks anywhere on the document
  document.addEventListener("click", function (event) {
    // Check if the click happened outside of the select element
    if (!countries.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      countries.blur();  // This will reset the background color
    }

    if (!states.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      states.blur();  // This will reset the background color
    }
  });


  // Buttons
  const editButton = document.getElementById("profile-edit");
  const saveButton = document.getElementById("profile-save");
  const resetButton = document.getElementById("profile-reset");

  // Inputs
  const role = document.getElementById("role");
  const email = document.getElementById("email");
  const firstName = document.getElementById("first-name");
  const lastName = document.getElementById("last-name");
  const phone = document.getElementById("phone");
  const mobile = document.getElementById("mobile");
  const city = document.getElementById("city");

  // Clear errors when inputting
  if (role) {
    role.addEventListener("change", () => {
      errRole.innerText = "";
    });
  }

  if (email) {
    email.addEventListener("change", () => {
      errEmail.innerText = "";
    });
  }

  if (firstName) {
    firstName.addEventListener("change", () => {
      errFname.innerText = "";
    });
  }

  if (lastName) {
    lastName.addEventListener("change", () => {
      errLname.innerText = "";
    });
  }

  if (phone) {
    phone.addEventListener("change", () => {
      errPhone.innerText = "";
    });
  }

  if (mobile) {
    mobile.addEventListener("change", () => {
      errMobile.innerText = "";
    });
  }

  if (city) {
    city.addEventListener("change", () => {
      errCity.innerText = "";
    });
  }


  // Labels
  const status = document.getElementById("status");

  // Errors
  const errRole = document.getElementById("err-role");
  const errEmail = document.getElementById("err-email");
  const errFname = document.getElementById("err-fname");
  const errLname = document.getElementById("err-lname");
  const errPhone = document.getElementById("err-phone");
  const errMobile = document.getElementById("err-mobile");
  const errCountry = document.getElementById("err-country");
  const errState = document.getElementById("err-state");
  const errCity = document.getElementById("err-city");

  const originalValues = {
    role: role.value,
    email: email.value,
    firstName: firstName.value,
    lastName: lastName.value,
    phone: stripNonNumeric(phone.value),
    mobile: stripNonNumeric(mobile.value),
    country: countries.value,
    state: states.value,
    city: city.value,
  };

  phone.value = formatUSPhone(phone.value);
  mobile.value = formatUSPhone(mobile.value);


  if (editButton) {
    editButton.addEventListener("click", (e) => {
      e.preventDefault();

      editButton.innerText = "Pending";
      editButton.setAttribute("disabled", "true");
      editButton.classList.add("editing");
      status.classList.remove("hidden");


      email.removeAttribute("readonly");
      firstName.removeAttribute("readonly");
      lastName.removeAttribute("readonly");
      phone.removeAttribute("readonly");
      mobile.removeAttribute("readonly");
      city.removeAttribute("readonly");

      role.removeAttribute("disabled");
      countries.removeAttribute("disabled");
      states.removeAttribute("disabled");


      saveButton.removeAttribute("disabled");
      resetButton.removeAttribute("disabled");
      saveButton.classList.remove("hidden");
      resetButton.classList.remove("hidden");
      saveButton.style.opacity = 1;
      resetButton.style.opacity = 1;
    });
  }


  if (resetButton) {
    resetButton.addEventListener("click", (e) => {
      e.preventDefault();

      saveButton.setAttribute("disabled", "true");
      saveButton.classList.add("hidden");
      saveButton.style.opacity = 0;
      resetButton.setAttribute("disabled", "true");
      resetButton.classList.add("hidden");
      resetButton.style.opacity = 0;


      role.value = originalValues.role;
      email.value = originalValues.email;
      firstName.value = originalValues.firstName;
      lastName.value = originalValues.lastName;
      phone.value = formatUSPhone(originalValues.phone);
      mobile.value = formatUSPhone(originalValues.mobile);
      countries.value = originalValues.country;

      states.innerHTML = "";
      // Line below!
      if (statesByCountry[countries.value]) {
        statesByCountry[countries.value]["states"].forEach((state, idx) => {
          const newOption = document.createElement('option');

          if (idx === 0) {
            newOption.classList.add("c-666");
          }
          if (state === originalValues.state) {
            newOption.setAttribute("selected", "true");
            states.value = state;
          }
          newOption.classList.add("profile");
          newOption.value = state;
          newOption.textContent = state;

          states.appendChild(newOption);
        });
      } else {
        const newOption = document.createElement('option');
        newOption.classList.add("profile");
        newOption.textContent = "--Please choose a country first--";
        states.appendChild(newOption);
      }

      role.setAttribute("disabled", "true");
      states.setAttribute("disabled", "true");
      countries.setAttribute("disabled", "true");

      city.value = originalValues.city;

      // Reset form errors
      errRole.innerText = "";
      errEmail.innerText = "";
      errFname.innerText = "";
      errLname.innerText = "";
      errPhone.innerText = "";
      errMobile.innerText = "";
      errCity.innerText = "";

      // Re-apply attributes
      email.setAttribute("readonly", "true");
      firstName.setAttribute("readonly", "true");
      lastName.setAttribute("readonly", "true");
      phone.setAttribute("readonly", "true");
      mobile.setAttribute("readonly", "true");
      city.setAttribute("readonly", "true");

      editButton.classList.remove("editing");
      editButton.classList.remove("failure");
      editButton.innerText = "Edit profile";
      editButton.removeAttribute("disabled");
      status.classList.add("hidden");
    });
  }

  if (saveButton) {
    saveButton.addEventListener("click", async (e) => {
      e.preventDefault();

      // If no values have changed, we will not send a request.
      let isEmpty = true;

      const newRole = role.value === originalValues.role ? null : role.value;
      if (newRole) isEmpty = false;
      const newEmail = email.value === originalValues.email ? null : email.value;
      if (newEmail) isEmpty = false;      
      const newFirstName = firstName.value === originalValues.firstName ? null : firstName.value;
      if (newFirstName) isEmpty = false;
      const newLastName = lastName.value === originalValues.lastName ? null : lastName.value;
      if (newLastName) isEmpty = false;
      const newPhone = stripNonNumeric(phone.value) === originalValues.phone ? null : stripNonNumeric(phone.value);
      if (newPhone) isEmpty = false;
      const newMobile = stripNonNumeric(mobile.value) === originalValues.mobile ? null : stripNonNumeric(mobile.value);
      if (newMobile) isEmpty = false;
      const newCountry = countries.value === originalValues.country ? null : countries.value;
      if (newCountry) isEmpty = false;
      const newState = states.value === originalValues.state ? null : states.value;
      if (newState) isEmpty = false;
      const newCity = city.value === originalValues.city ? null : city.value;
      if (newCity) isEmpty = false;

      if (isEmpty) {
        return
      }

      // Verify form values
      const body = {
        role_id: parseInt(newRole, 10),
        email: newEmail,
        first_name: newFirstName, // 64
        last_name: newLastName, // 64
        phone: newPhone, // 15
        mobile: newMobile, // 15
        country: newCountry, // 96
        state: newState, // 96
        city: newCity, // 96
      };

      let allValid = true;

      if (body.email) {
        if (!evalEmailSubmit(body.email)) {
          allValid = false;
          errEmail.innerText = "Invalid email.";
        }
      }

      if (body.first_name) {
        if (!validateAlphabeticNoSpace(body.first_name, 64)) {
          allValid = false;
          errFname.innerText = "Invalid first name.";
        }
      }

      if (body.last_name) {
        if (!validateAlphabeticNoSpace(body.last_name, 64)) {
          allValid = false;
          errLname.innerText = "Invalid last name.";
        }
      }

      if (body.phone) {
        if (!validatePhone(body.phone)) {
          allValid = false;
          errPhone.innerText = "Invalid phone number.";
        }
      }

      if (body.mobile) {
        if (!validatePhone(body.mobile)) {
          allValid = false;
          errMobile.innerText = "Invalid mobile number.";
        }
      }


      // It should be impossible to select an invalid value for Country or State.

      if (body.city) {
        if (!validateAlphabeticWSpace(body.city, 96)) {
          allValid = false;
          errCity.innerText = "Invalid city name.";
        }
      }

      // We shall not submit form if we detect input errors.
      if (!allValid) {
        return
      }

      // Reset all errors which may have been populated from a previous form submission or attempted submission.
      errEmail.innerText = "";
      errFname.innerText = "";
      errLname.innerText = "";
      errPhone.innerText = "";
      errMobile.innerText = "";
      errCity.innerText = "";

      // If form values are valid, proceed to submission.

      resetButton.setAttribute("disabled", "true");
      saveButton.setAttribute("disabled", "true");

      // Set Loading Spinner on submit button.
      saveButton.innerHTML = `<div id="submit-loader" class="submit-loader-green">
        <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
      </div>`;

      editButton.classList.remove("editing");
      editButton.innerText = "Processing";
      editButton.classList.add("sending");

      const segments = window.location.pathname.split('/');
      // segments = ["", "admins", "profile", "1"]
      const id = segments[3];

      // Send request
      const csrfToken = getCookie("seasurfarama");
      const res = await fetch(`/admins/edit/${id}`, {
        method: "PUT",
        headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
        body: JSON.stringify(body),
      });

      const contentType = res.headers.get("Content-Type");
      if (res.ok) {
        let contentType = res.headers.get("Content-Type");

        if (contentType === "application/json") {
          const body = await res.json();
          window.location = body.location;
        }        
      } else {
        if (res.status === 500) {
          window.location = "/errors/500";
        }

        editButton.classList.remove("sending");
        editButton.innerText = "Failure";
        editButton.classList.add("failure");

        if (contentType === "application/json") {
          const body = await res.json();

          if (body.role) {
            errRole.innerText = body.role;
          }
          if (body.email) {
            errEmail.innerText = body.last_name;
          }
          if (body.first_name) {
            errFname.innerText = body.first_name;
          }
          if (body.last_name) {
            errLname.innerText = body.last_name;
          }
          if (body.phone) {
            errPhone.innerText = body.phone;
          }
          if (body.mobile) {
            errMobile.innerText = body.mobile;
          }
          if (body.city) {
            errCity.innerText = body.city;
          }
        }


        saveButton.innerText = "Save";
        saveButton.removeAttribute("disabled");
        resetButton.removeAttribute("disabled");
      }
    });
  }


});