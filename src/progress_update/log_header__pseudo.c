// sockfd stands for socket file descriptor
// header_line variable name guessed
int log_header(char* header_line, int* sockfd) {
  int addrlen = 16; // at -0x1c
  char dst_address[INET_ADDRSTRLEN]; // at -0x30
  struct sockaddr_in in_address; // at -0x40

  // returns 0 if successful, returns -1 if unsuccessful
  // Overwrite addrlen and addr of the found address
  // second argument takes a struct sockaddr *, so we just cast the &in_address rather than passing &(in_address.sin_addr)
  int sock_status = getsockname(*sockfd, (struct sockaddr*)&in_address, &addrlen);

  if (sock_status == 0) {
  
    // returns a dst (non-null) on success, return NULL on failure
    // AF_INET = 2 and AF_INET6 = 10 and INET_ADDRSTRLEN = 16
    // 16 bytes available in dst_address string buffer
    char* result = inet_ntop(AF_INET, &(in_address.sin_addr), dst_address, INET_ADDRSTRLEN);
  
    if (result != NULL) {
      // 0x800 is 2048
      char buffer[2048]; // at -0x840
      
      // fills the buffer with zeros
      memset(buffer, 0, sizeof(buffer));
      
      // newline (\n or 0x0a) instead of a dot before the last %s
      // rename file_extension to header_line for clarity, it's likely raw HTTP header 
      sprintf(buffer, "Request from %-15s at fd %-10d\n%s", dst_address, *sockfd, header_line);
			// sprinf does NOT check the length of the destination buffer, so if the formatted string is longer than 2048 bytes, it will cause a buffer overflow. It will keep writing past the end of the buffer until it hits a null terminator \0 in the source strings.
			// buffer starts at -0x840 and ends at -0x40 (2048 bytes)
			// if an attacker sends an HTTP header (header_line) larger than ~2000 bytes, sprintf will keep writing past -0x40
			// -> overflow directly into in_address (-0x40), dst_address (-0x30), addrlen (-0x1c), and the spilled registers (rbx, r14, r15)
			// -> will overwrite the caller's rbp (-0x0) and the return address (+0x8)!
      
      // Prints the log to the console
      puts(buffer);
      
      FILE* log_file = fopen("../server.log", "a");
      
      if (log_file != 0) {
        // Hex bytes are 25 73 0a 0a 00 -> %s\n\n
        fprintf(log_file, "%s\n\n", buffer);
        
        fclose(log_file);        
        
        // At 4027cb, if successful, the function executes mov eax, DWORD PTR [rbx], 
        // which moves *sockfd into the return register. 
        // Returns the socket file descriptor on success.
        return *sockfd;
      }
    }
  }

  return -1;
}
























// == V3 ==

// sockfd stand for socked file descriptor
// file_extension variable name guessed
void log_header(char* file_extension, int* sockfd) {
	int addrlen = 16; // at 0x1c
	char dst_address[INET_ADDRSTRLEN]; // at -0x30
    	struct sockaddr_in in_address; // at -0x40

	// returns 0 if successful returns -1 if unsuccesful
	// Overwrite addrlen and addr of the found address
	int socked_status = getsockname(*sockfd, &(in_address.sin_addr), &addrlen);

	if (socked_status == 0) {

	
		// returns a dst (non-null) on success, return NULL on failure
		// AF_INET = 2 and AF_INET6 = 10 and INET_ADDRSTRLEN = 16
		// 16 bytes available in dst_address string buffer
		char* result = inet_ntop(AF_INET, &in_address, dst_address, INET_ADDRSTRLEN);
	
		if (result != NULL) {
			// 0x800 is 2048
		    	char buffer[2048]; // at -0x840
		    	// fills the buffer with zeros
			memset(buffer, 0, sizeof(buffer));
			
			sprintf(buffer, "Request from %-15s at fd %-10d.%s", dst_address, *sockfd, file_extension);
			
			// Prints the log to the console
			puts(buffer);
			
			std::FILE* log_file = fopen("../server.log", "a");
			
			if (log_file != 0) {
				fprintf(log_file, "%s..", buffer);
				return fclose(log_file);
			}
		}
	}


	return -1;
}


/*
Char has a size of 1 byte, so a char array of 16 long is 16 bytes long


typedef uint32_t in_addr_t; // 4 byte

struct in_addr {
	in_addr_t s_addr;
};
           

typedef unsigned short sa_family_t; // is 2 byte

struct sockaddr {
	sa_family_t sa_family;
	char        sa_data[14];
}



AHHHH fix, this is the real structure jeez
typedef uint16_t in_port_t; // 2 byte?

struct sockaddr_in {
	sa_family_t     sin_family;     // AF_INET
	in_port_t       sin_port;       // Port number
	struct in_addr  sin_addr;       // IPv4 address
};
           
*/


// == OLD ==



// == V2 ==

void log_header(char* file_extension, int* sockfd) {
	int addrlen = 16; // at 0x1c
	char dst_address[INET_ADDRSTRLEN]; // at -0x30
	struct in_addr src_addr; // at -0x3c
    	struct sockaddr addr; // at -0x40

	// returns 0 if successful returns -1 if unsuccesful
	// Overwrite addrlen and addr of the found address
	int socked_status = getsockname(*sockfd, &addr, &addrlen);

	if (socked_status == 0) {

	
		// returns a dst (non-null) on success, return NULL on failure
		// AF_INET = 2 and AF_INET6 = 10 and INET_ADDRSTRLEN = 16
		// 16 bytes available in dst_address string buffer
		char* result = inet_ntop(AF_INET, &src_addr, dst_address, INET_ADDRSTRLEN);
	
		if (result != NULL) {
			// 0x800 is 2048
		    	char buffer[2048]; // at -0x840
		    	// fills the buffer with zeros
			memset(buffer, 0, sizeof(buffer));
			
			sprintf(buffer, "Request from %-15s at fd %-10d.%s", dst_address, *sockfd, file_extension);
			
			// Prints the log to the console
			puts(buffer);
			
			std::FILE* log_file = fopen("../server.log", "a");
			
			if (log_file != 0) {
				fprintf(log_file, "%s..", buffer);
				return fclose(log_file);
			}
		}
	}


	return -1;
}


// == V1 == 


char* buffer; // pointer at [rbp-0x840]

// sockfd stand for socked file descriptor
// file_extension variable name guessed
void log_header(char* file_extension, int* sockfd) {
	int var = 16;
    	struct sockaddr addr; // pointer in [rbp-0x40]
    	struct in_addr src_addr; // pointer in [rbp-0x3c]
    		
    	socklen_t addrlen = sizeof(addr); // pointer in [rbp-0x1c]
    	char* dst_address; // pointer in [rbp-0x30]

	
	// returns 0 if successful returns -1 if unsuccesful
	int socked_status = getsockname(*sockfd, &addr, &addrlen);

	if (socked_status == 0) {
		// returns a dst (non-null) on success, return NULL on failure
		// AF_INET = 2 and AF_INET6 = 10
		char* string_address = inet_ntop(AF_INET, &src_addr, dst_address, 16);
	
		if (string_address != NULL) {
			memset(buffer, 0, 2048);
			
			sprintf(buffer, "Request from %-15s at fd %-10d.%s", dst_address, sockfd, file_extension);
			
			// Prints the log to the console
			puts(buffer);
			
			std::FILE* log_file = fopen("../server.log", "a");
			
			if (log_file != 0) {
				fprintf(log_file, "%s..", buffer);
				return fclose(log_file);
			}
		}
	}


	return -1;
}






